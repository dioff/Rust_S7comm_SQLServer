use crate::app_state::{AppState, ConnectionStatus, PlcConnection, SqlServerConnection};
use crate::database::{PlcConfigDb, SqlServerConfigDb};
use crate::plc::{PlcConfig, PlcManager};
use crate::sqlserver::{SqlServerConfig, SqlServerManager};
use serde::{Deserialize, Serialize};
use tauri::State;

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
            connections.insert(
                id,
                PlcConnection {
                    manager,
                    status: ConnectionStatus::Connected,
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
