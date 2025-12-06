use crate::app_state::{AppState, ConnectionStatus, PlcConnection, SqlServerConnection, HeartbeatConfig, BusinessHandlerConfig, BusinessHandlerState};
use crate::database::{PlcConfigDb, SqlServerConfigDb, GluingOperationLog, WiringOperationLog};
use crate::plc::{PlcConfig, PlcManager};
use crate::sqlserver::{SqlServerConfig, SqlServerManager};
use crate::business_logic::{GluingDeviceHandler, WiringDeviceHandler};
use serde::{Deserialize, Serialize};
use tauri::State;
use std::sync::{Arc, Mutex};

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginResponse {
    pub success: bool,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StatusResponse {
    pub plc_statuses: Vec<(i32, String, ConnectionStatus)>,
    pub sqlserver_statuses: Vec<(i32, String, ConnectionStatus)>,
}

/// 用户登录
#[tauri::command]
pub async fn login(
    state: State<'_, AppState>,
    request: LoginRequest,
) -> Result<LoginResponse, String> {
    match state.database.verify_user(&request.username, &request.password) {
        Ok(true) => {
            state.set_logged_in(true);
            Ok(LoginResponse {
                success: true,
                message: "登录成功".to_string(),
            })
        }
        Ok(false) => Ok(LoginResponse {
            success: false,
            message: "用户名或密码错误".to_string(),
        }),
        Err(e) => Ok(LoginResponse {
            success: false,
            message: format!("登录失败: {}", e),
        }),
    }
}

/// 退出登录
#[tauri::command]
pub async fn logout(state: State<'_, AppState>) -> Result<(), String> {
    state.set_logged_in(false);
    Ok(())
}

/// 检查登录状态
#[tauri::command]
pub async fn check_login(state: State<'_, AppState>) -> Result<bool, String> {
    Ok(state.is_logged_in())
}

/// 修改密码
#[tauri::command]
pub async fn change_password(
    state: State<'_, AppState>,
    username: String,
    new_password: String,
) -> Result<String, String> {
    state
        .database
        .update_password(&username, &new_password)
        .map_err(|e| e.to_string())?;
    Ok("密码修改成功".to_string())
}

/// 获取所有PLC配置
#[tauri::command]
pub async fn get_plc_configs(state: State<'_, AppState>) -> Result<Vec<PlcConfigDb>, String> {
    state
        .database
        .get_plc_configs()
        .map_err(|e| e.to_string())
}

/// 保存PLC配置
#[tauri::command]
pub async fn save_plc_config(
    state: State<'_, AppState>,
    config: PlcConfigDb,
) -> Result<i64, String> {
    state
        .database
        .save_plc_config(&config)
        .map_err(|e| e.to_string())
}

/// 删除PLC配置
#[tauri::command]
pub async fn delete_plc_config(state: State<'_, AppState>, id: i32) -> Result<(), String> {
    // 先断开连接
    let mut connections = state.plc_connections.write().await;
    if let Some(conn) = connections.remove(&id) {
        let _ = conn.manager.disconnect();
    }

    state
        .database
        .delete_plc_config(id)
        .map_err(|e| e.to_string())
}

/// 获取所有SQL Server配置
#[tauri::command]
pub async fn get_sqlserver_configs(
    state: State<'_, AppState>,
) -> Result<Vec<SqlServerConfigDb>, String> {
    state
        .database
        .get_sqlserver_configs()
        .map_err(|e| e.to_string())
}

/// 保存SQL Server配置
#[tauri::command]
pub async fn save_sqlserver_config(
    state: State<'_, AppState>,
    config: SqlServerConfigDb,
) -> Result<i64, String> {
    state
        .database
        .save_sqlserver_config(&config)
        .map_err(|e| e.to_string())
}

/// 删除SQL Server配置
#[tauri::command]
pub async fn delete_sqlserver_config(state: State<'_, AppState>, id: i32) -> Result<(), String> {
    // 先断开连接
    let mut connections = state.sqlserver_connections.write().await;
    connections.remove(&id);

    state
        .database
        .delete_sqlserver_config(id)
        .map_err(|e| e.to_string())
}

/// 连接PLC
#[tauri::command]
pub async fn connect_plc(state: State<'_, AppState>, id: i32) -> Result<String, String> {
    let config_db = state
        .database
        .get_plc_configs()
        .map_err(|e| e.to_string())?
        .into_iter()
        .find(|c| c.id == id)
        .ok_or_else(|| "PLC配置不存在".to_string())?;

    let config = PlcConfig::new(&config_db.ip, config_db.rack, config_db.slot);
    let manager = PlcManager::new(config).map_err(|e| e.to_string())?;

    // 尝试连接
    match manager.connect() {
        Ok(_) => {
            let mut connections = state.plc_connections.write().await;

            // 配置心跳监控
            let heartbeat_config = if config_db.heartbeat_db > 0 {
                Some(HeartbeatConfig {
                    db: config_db.heartbeat_db,
                    byte: config_db.heartbeat_byte,
                    bit: config_db.heartbeat_bit,
                })
            } else {
                None
            };

            connections.insert(
                id,
                PlcConnection {
                    manager,
                    status: ConnectionStatus::Connected,
                    last_heartbeat_change: None,
                    last_heartbeat_value: None,
                    heartbeat_config,
                },
            );
            Ok("PLC连接成功".to_string())
        }
        Err(e) => {
            let mut connections = state.plc_connections.write().await;
            connections.insert(
                id,
                PlcConnection {
                    manager,
                    status: ConnectionStatus::Error(e.to_string()),
                    last_heartbeat_change: None,
                    last_heartbeat_value: None,
                    heartbeat_config: None,
                },
            );
            Err(format!("PLC连接失败: {}", e))
        }
    }
}

/// 断开PLC连接
#[tauri::command]
pub async fn disconnect_plc(state: State<'_, AppState>, id: i32) -> Result<String, String> {
    let mut connections = state.plc_connections.write().await;
    if let Some(conn) = connections.remove(&id) {
        conn.manager.disconnect().map_err(|e| e.to_string())?;
        Ok("PLC已断开连接".to_string())
    } else {
        Err("PLC未连接".to_string())
    }
}

/// 连接SQL Server
#[tauri::command]
pub async fn connect_sqlserver(state: State<'_, AppState>, id: i32) -> Result<String, String> {
    let config_db = state
        .database
        .get_sqlserver_configs()
        .map_err(|e| e.to_string())?
        .into_iter()
        .find(|c| c.id == id)
        .ok_or_else(|| "SQL Server配置不存在".to_string())?;

    let config = SqlServerConfig::new(
        &config_db.host,
        config_db.port,
        &config_db.database,
        &config_db.username,
        &config_db.password,
    );

    let mut manager = SqlServerManager::new(config);

    // 尝试连接
    match manager.connect().await {
        Ok(_) => {
            let mut connections = state.sqlserver_connections.write().await;
            connections.insert(
                id,
                SqlServerConnection {
                    manager,
                    status: ConnectionStatus::Connected,
                },
            );
            Ok("SQL Server连接成功".to_string())
        }
        Err(e) => {
            let mut connections = state.sqlserver_connections.write().await;
            connections.insert(
                id,
                SqlServerConnection {
                    manager,
                    status: ConnectionStatus::Error(e.to_string()),
                },
            );
            Err(format!("SQL Server连接失败: {}", e))
        }
    }
}

/// 断开SQL Server连接
#[tauri::command]
pub async fn disconnect_sqlserver(state: State<'_, AppState>, id: i32) -> Result<String, String> {
    let mut connections = state.sqlserver_connections.write().await;
    if connections.remove(&id).is_some() {
        Ok("SQL Server已断开连接".to_string())
    } else {
        Err("SQL Server未连接".to_string())
    }
}

/// 获取所有连接状态
#[tauri::command]
pub async fn get_connection_status(
    state: State<'_, AppState>,
) -> Result<StatusResponse, String> {
    let plc_configs = state
        .database
        .get_plc_configs()
        .map_err(|e| e.to_string())?;
    let sqlserver_configs = state
        .database
        .get_sqlserver_configs()
        .map_err(|e| e.to_string())?;

    let mut plc_statuses = Vec::new();
    for config in plc_configs {
        // 主动验证PLC连接状态
        let status = {
            let mut connections = state.plc_connections.write().await;
            if let Some(conn) = connections.get_mut(&config.id) {
                // 检查连接是否还有效
                if conn.manager.is_connected() {
                    ConnectionStatus::Connected
                } else if matches!(conn.status, ConnectionStatus::Connected) {
                    // 连接已断开，更新状态
                    conn.status = ConnectionStatus::Error("连接已断开".to_string());
                    conn.status.clone()
                } else {
                    conn.status.clone()
                }
            } else {
                ConnectionStatus::Disconnected
            }
        };

        plc_statuses.push((config.id, config.name, status));
    }

    let mut sqlserver_statuses = Vec::new();
    for config in sqlserver_configs {
        // 主动验证SQL Server连接状态
        let status = {
            let mut connections = state.sqlserver_connections.write().await;
            if let Some(conn) = connections.get_mut(&config.id) {
                // 验证连接是否还有效
                match conn.manager.verify_connection().await {
                    Ok(true) => ConnectionStatus::Connected,
                    Ok(false) => {
                        // 连接已失效，更新状态
                        conn.status = ConnectionStatus::Error("连接已断开".to_string());
                        conn.status.clone()
                    }
                    Err(e) => {
                        conn.status = ConnectionStatus::Error(e.to_string());
                        conn.status.clone()
                    }
                }
            } else {
                ConnectionStatus::Disconnected
            }
        };

        sqlserver_statuses.push((config.id, config.name, status));
    }

    Ok(StatusResponse {
        plc_statuses,
        sqlserver_statuses,
    })
}

/// 测试PLC连接
#[tauri::command]
pub async fn test_plc_connection(config: PlcConfigDb) -> Result<String, String> {
    let plc_config = PlcConfig::new(&config.ip, config.rack, config.slot);
    let manager = PlcManager::new(plc_config).map_err(|e| e.to_string())?;

    manager.connect().map_err(|e| e.to_string())?;
    let is_connected = manager.is_connected();
    manager.disconnect().map_err(|e| e.to_string())?;

    if is_connected {
        Ok("连接测试成功".to_string())
    } else {
        Err("连接测试失败".to_string())
    }
}

/// 测试SQL Server连接
#[tauri::command]
pub async fn test_sqlserver_connection(config: SqlServerConfigDb) -> Result<String, String> {
    let sql_config = SqlServerConfig::new(
        &config.host,
        config.port,
        &config.database,
        &config.username,
        &config.password,
    );

    let mut manager = SqlServerManager::new(sql_config);
    manager.connect().await.map_err(|e| e.to_string())?;

    if manager.is_connected() {
        Ok("连接测试成功".to_string())
    } else {
        Err("连接测试失败".to_string())
    }
}

/// 尝试翻转心跳位
#[tauri::command]
pub async fn toggle_heartbeat(state: State<'_, AppState>, id: i32) -> Result<String, String> {
    let mut connections = state.plc_connections.write().await;

    if let Some(conn) = connections.get_mut(&id) {
        if let Some(hb_config) = &conn.heartbeat_config {
            // 读取当前心跳值
            let current = conn.manager
                .read_bool(hb_config.db, hb_config.byte, hb_config.bit)
                .map_err(|e| e.to_string())?;

            // 翻转心跳值
            let new_value = !current;
            conn.manager
                .write_bool(hb_config.db, hb_config.byte, hb_config.bit, new_value)
                .map_err(|e| format!("写入心跳失败: {}", e))?;

            // 更新心跳状态
            conn.last_heartbeat_value = Some(new_value);
            conn.last_heartbeat_change = Some(std::time::Instant::now());
            conn.status = ConnectionStatus::Connected;

            Ok(format!("心跳已更新: {} -> {}", current, new_value))
        } else {
            Err("未配置心跳变量".to_string())
        }
    } else {
        Err("PLC未连接".to_string())
    }
}

/// 检查心跳超时
#[tauri::command]
pub async fn check_heartbeat_timeout(state: State<'_, AppState>) -> Result<Vec<i32>, String> {
    use std::time::Duration;

    let mut connections = state.plc_connections.write().await;
    let mut timeout_plcs = Vec::new();

    for (id, conn) in connections.iter_mut() {
        // 只检查已配置心跳且之前连接正常的PLC
        if conn.heartbeat_config.is_some() && matches!(conn.status, ConnectionStatus::Connected) {
            if let Some(last_change) = conn.last_heartbeat_change {
                // 超过12秒未更新心跳，认为连接断开 (9秒间隔 + 3秒容错)
                if last_change.elapsed() > Duration::from_secs(12) {
                    conn.status = ConnectionStatus::Error("心跳超时".to_string());
                    timeout_plcs.push(*id);
                }
            }
        }
    }

    Ok(timeout_plcs)
}

/// 启动业务处理器
#[tauri::command]
pub async fn start_business_handler(
    state: State<'_, AppState>,
    config: BusinessHandlerConfig,
) -> Result<String, String> {
    use crate::app_state::BusinessHandler;
    use crate::business_logic::{BusinessType, WiringAddressConfig};

    // 检查PLC和SQL Server是否已连接
    let plc_connections = state.plc_connections.read().await;
    let sqlserver_connections = state.sqlserver_connections.read().await;

    if !plc_connections.contains_key(&config.plc_id) {
        return Err(format!("PLC ID {} 未连接", config.plc_id));
    }

    if !sqlserver_connections.contains_key(&config.sqlserver_id) {
        return Err(format!("SQL Server ID {} 未连接", config.sqlserver_id));
    }

    drop(plc_connections);
    drop(sqlserver_connections);

    // 从数据库获取PLC配置以确定业务类型
    let plc_config_db = state
        .database
        .get_plc_configs()
        .map_err(|e| e.to_string())?
        .into_iter()
        .find(|c| c.id == config.plc_id)
        .ok_or_else(|| "PLC配置不存在".to_string())?;

    // 根据业务类型创建处理器
    let handler = if let Some(business_type_str) = &plc_config_db.business_type {
        if business_type_str == "Gluing" {
            // 使用涂胶业务的默认配置
            let plc_config = BusinessType::Gluing.get_default_plc_config();
            BusinessHandler::Gluing(GluingDeviceHandler::new(plc_config))
        } else if business_type_str == "Wiring" {
            // 从数据库配置创建PLC1配置
            let plc1_config = WiringAddressConfig {
                db_number: plc_config_db.wiring_db,
                signal_byte: plc_config_db.wiring_signal_byte,
                signal_bit: plc_config_db.wiring_signal_bit,
                barcode_start: plc_config_db.wiring_barcode_start,
                barcode_max_len: plc_config_db.wiring_barcode_len as usize,
                pokayoka_code_start: plc_config_db.wiring_pokayoka_start,
                pokayoka_code_max_len: plc_config_db.wiring_pokayoka_len as usize,
                time_start: plc_config_db.wiring_time_start,
            };

            // 如果配置了PLC2，获取PLC2的配置
            let plc2_config = if let Some(plc2_id) = config.plc2_id {
                let plc2_config_db = state
                    .database
                    .get_plc_configs()
                    .map_err(|e| e.to_string())?
                    .into_iter()
                    .find(|c| c.id == plc2_id)
                    .ok_or_else(|| format!("PLC2配置不存在: ID {}", plc2_id))?;

                Some(WiringAddressConfig {
                    db_number: plc2_config_db.wiring_db,
                    signal_byte: plc2_config_db.wiring_signal_byte,
                    signal_bit: plc2_config_db.wiring_signal_bit,
                    barcode_start: plc2_config_db.wiring_barcode_start,
                    barcode_max_len: plc2_config_db.wiring_barcode_len as usize,
                    pokayoka_code_start: plc2_config_db.wiring_pokayoka_start,
                    pokayoka_code_max_len: plc2_config_db.wiring_pokayoka_len as usize,
                    time_start: plc2_config_db.wiring_time_start,
                })
            } else {
                None
            };

            BusinessHandler::Wiring(WiringDeviceHandler::new(plc1_config, plc2_config))
        } else {
            return Err(format!("不支持的业务类型: {}", business_type_str));
        }
    } else {
        return Err("PLC未配置业务类型".to_string());
    };

    let stop_signal = Arc::new(Mutex::new(false));
    let stop_signal_clone = stop_signal.clone();

    let handler_state = BusinessHandlerState {
        config: config.clone(),
        handler,
        is_running: true,
        stop_signal,
    };

    // 保存处理器状态
    let mut handlers = state.business_handlers.write().await;
    handlers.insert(config.id, handler_state);
    drop(handlers);

    // 克隆需要的Arc引用，避免借用state
    let plc_connections_ref = state.plc_connections.clone();
    let sqlserver_connections_ref = state.sqlserver_connections.clone();
    let database_ref = state.database.clone();
    let business_handlers_ref = state.business_handlers.clone();
    let config_clone = config.clone();

    // 启动后台任务
    tauri::async_runtime::spawn(async move {
        let poll_interval = std::time::Duration::from_millis(config_clone.poll_interval_ms);
        println!("[业务处理器 {}] 后台任务已启动，轮询间隔: {}ms", config_clone.id, config_clone.poll_interval_ms);

        loop {
            // 检查停止信号
            if *stop_signal_clone.lock().unwrap() {
                println!("[业务处理器 {}] 收到停止信号，退出循环", config_clone.id);
                break;
            }

            // 获取处理器类型并克隆handler
            let handler_clone = {
                let handlers_read = business_handlers_ref.read().await;
                match handlers_read.get(&config_clone.id) {
                    Some(handler_state) => handler_state.handler.clone(),
                    None => break,
                }
            };

            // 根据业务类型执行不同的处理逻辑
            match &handler_clone {
                BusinessHandler::Gluing(gluing_handler) => {
                    // 涂胶业务逻辑
                    let plc_connections = plc_connections_ref.read().await;
                    let mut sqlserver_connections = sqlserver_connections_ref.write().await;

                    if let (Some(plc_conn), Some(sql_conn)) = (
                        plc_connections.get(&config_clone.plc_id),
                        sqlserver_connections.get_mut(&config_clone.sqlserver_id),
                    ) {
                        match gluing_handler.process(config_clone.plc_id, &plc_conn.manager, &mut sql_conn.manager, &database_ref).await {
                            Ok(processed) => {
                                if processed {
                                    println!("[涂胶业务处理器 {}] 数据处理完成", config_clone.id);
                                }
                            }
                            Err(e) => {
                                eprintln!("[涂胶业务处理器 {}] 处理失败: {}", config_clone.id, e);
                            }
                        }
                    }
                    drop(plc_connections);
                    drop(sqlserver_connections);
                }
                BusinessHandler::Wiring(wiring_handler) => {
                    // 布线业务逻辑
                    // 检查signal（只对barcode发送设备检查）
                    let plc_connections = plc_connections_ref.read().await;

                    if let Some(plc1_conn) = plc_connections.get(&config_clone.plc_id) {
                        match wiring_handler.check_signal(&plc1_conn.manager) {
                            Ok(true) => {
                                println!("[布线业务处理器 {}] 检测到signal=True", config_clone.id);

                                // 读取barcode和时间
                                match wiring_handler.read_barcode_from_plc(&plc1_conn.manager) {
                                    Ok((barcode, time)) => {
                                        println!("[布线业务处理器 {}] 读取到barcode: {}", config_clone.id, barcode);
                                        drop(plc_connections);

                                        // 插入到SQL Server并获取PokayokaCode
                                        let mut sqlserver_connections = sqlserver_connections_ref.write().await;
                                        if let Some(sql_conn) = sqlserver_connections.get_mut(&config_clone.sqlserver_id) {
                                            match wiring_handler.insert_and_get_pokayoka_code(&mut sql_conn.manager, &barcode, &time).await {
                                                Ok(pokayoka_code) => {
                                                    drop(sqlserver_connections);

                                                    // 写入PokayokaCode到PLC1和PLC2
                                                    let plc_connections_write = plc_connections_ref.read().await;
                                                    let mut write_success = true;

                                                    // 写入PLC1
                                                    if let Some(plc1) = plc_connections_write.get(&config_clone.plc_id) {
                                                        if let Err(e) = wiring_handler.write_pokayoka_code_to_plc1(&plc1.manager, &pokayoka_code) {
                                                            eprintln!("[布线业务处理器 {}] 写入PLC1失败: {}", config_clone.id, e);
                                                            write_success = false;
                                                        }
                                                    }

                                                    // 写入PLC2（如果配置了）
                                                    if let Some(plc2_id) = config_clone.plc2_id {
                                                        if let Some(plc2) = plc_connections_write.get(&plc2_id) {
                                                            if let Err(e) = wiring_handler.write_pokayoka_code_to_plc2(&plc2.manager, &pokayoka_code) {
                                                                eprintln!("[布线业务处理器 {}] 写入PLC2失败: {}", config_clone.id, e);
                                                                write_success = false;
                                                            }
                                                        } else {
                                                            eprintln!("[布线业务处理器 {}] PLC2 ID {} 未连接", config_clone.id, plc2_id);
                                                            write_success = false;
                                                        }
                                                    }

                                                    drop(plc_connections_write);

                                                    // 重置signal
                                                    let plc_connections_reset = plc_connections_ref.read().await;
                                                    if let Some(plc1) = plc_connections_reset.get(&config_clone.plc_id) {
                                                        if let Err(e) = wiring_handler.reset_signal(&plc1.manager) {
                                                            eprintln!("[布线业务处理器 {}] 重置signal失败: {}", config_clone.id, e);
                                                        } else {
                                                            println!("[布线业务处理器 {}] signal已重置", config_clone.id);
                                                        }
                                                    }
                                                    drop(plc_connections_reset);

                                                    // 记录到SQLite
                                                    if let Err(e) = wiring_handler.log_to_sqlite(&database_ref, config_clone.plc_id, &barcode, &pokayoka_code, &time, write_success) {
                                                        eprintln!("[布线业务处理器 {}] 记录日志失败: {}", config_clone.id, e);
                                                    } else {
                                                        println!("[布线业务处理器 {}] 操作已记录到本地数据库", config_clone.id);
                                                    }
                                                }
                                                Err(e) => {
                                                    eprintln!("[布线业务处理器 {}] 获取PokayokaCode失败: {}", config_clone.id, e);
                                                    drop(sqlserver_connections);

                                                    // 重置signal
                                                    let plc_connections_reset = plc_connections_ref.read().await;
                                                    if let Some(plc1) = plc_connections_reset.get(&config_clone.plc_id) {
                                                        let _ = wiring_handler.reset_signal(&plc1.manager);
                                                    }
                                                }
                                            }
                                        } else {
                                            drop(sqlserver_connections);
                                        }
                                    }
                                    Err(e) => {
                                        eprintln!("[布线业务处理器 {}] 读取barcode失败: {}", config_clone.id, e);
                                        drop(plc_connections);
                                    }
                                }
                            }
                            Ok(false) => {
                                drop(plc_connections);
                            }
                            Err(e) => {
                                eprintln!("[布线业务处理器 {}] 检查signal失败: {}", config_clone.id, e);
                                drop(plc_connections);
                            }
                        }
                    } else {
                        drop(plc_connections);
                    }
                }
            }

            // 等待下次轮询
            tokio::time::sleep(poll_interval).await;
        }

        // 更新状态为已停止
        let mut handlers = business_handlers_ref.write().await;
        if let Some(handler_state) = handlers.get_mut(&config_clone.id) {
            handler_state.is_running = false;
        }
    });

    Ok(format!("业务处理器 {} 已启动", config.name))
}

/// 停止业务处理器
#[tauri::command]
pub async fn stop_business_handler(
    state: State<'_, AppState>,
    id: i32,
) -> Result<String, String> {
    let mut handlers = state.business_handlers.write().await;

    if let Some(handler_state) = handlers.get_mut(&id) {
        *handler_state.stop_signal.lock().unwrap() = true;
        handler_state.is_running = false;
        Ok(format!("业务处理器 {} 正在停止", id))
    } else {
        Err(format!("业务处理器 {} 不存在", id))
    }
}

/// 获取业务处理器状态
#[tauri::command]
pub async fn get_business_handler_status(
    state: State<'_, AppState>,
) -> Result<Vec<(i32, String, bool)>, String> {
    let handlers = state.business_handlers.read().await;

    let statuses: Vec<(i32, String, bool)> = handlers
        .iter()
        .map(|(id, handler_state)| {
            (*id, handler_state.config.name.clone(), handler_state.is_running)
        })
        .collect();

    Ok(statuses)
}

/// 获取操作日志
#[tauri::command]
pub async fn get_gluing_logs(
    state: State<'_, AppState>,
    limit: Option<i32>,
    offset: Option<i32>,
) -> Result<Vec<GluingOperationLog>, String> {
    state
        .database
        .get_gluing_logs(limit, offset)
        .map_err(|e| e.to_string())
}

/// 获取操作日志总数
#[tauri::command]
pub async fn get_gluing_logs_count(
    state: State<'_, AppState>,
) -> Result<i32, String> {
    state
        .database
        .get_gluing_logs_count()
        .map_err(|e| e.to_string())
}

/// 获取布线设备操作日志
#[tauri::command]
pub async fn get_wiring_logs(
    state: State<'_, AppState>,
    limit: Option<i32>,
    offset: Option<i32>,
) -> Result<Vec<WiringOperationLog>, String> {
    state
        .database
        .get_wiring_logs(limit, offset)
        .map_err(|e| e.to_string())
}

/// 获取布线设备操作日志总数
#[tauri::command]
pub async fn get_wiring_logs_count(
    state: State<'_, AppState>,
) -> Result<i32, String> {
    state
        .database
        .get_wiring_logs_count()
        .map_err(|e| e.to_string())
}

