use crate::database::Database;
use crate::plc::PlcManager;
use crate::sqlserver::SqlServerManager;
use crate::business_logic::{GluingDeviceHandler, WiringDeviceHandler};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tokio::sync::RwLock;

/// 连接状态
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ConnectionStatus {
    Disconnected,
    Connecting,
    Connected,
    Error(String),
}

/// PLC连接信息
#[derive(Clone)]
pub struct PlcConnection {
    pub manager: PlcManager,
    pub status: ConnectionStatus,
    pub last_heartbeat_change: Option<Instant>,
    pub last_heartbeat_value: Option<bool>,
    pub heartbeat_config: Option<HeartbeatConfig>,
}

/// 心跳配置
#[derive(Debug, Clone)]
pub struct HeartbeatConfig {
    pub db: i32,
    pub byte: i32,
    pub bit: u8,
}

/// SQL Server连接信息
pub struct SqlServerConnection {
    pub manager: SqlServerManager,
    pub status: ConnectionStatus,
}

/// 业务处理器配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessHandlerConfig {
    pub id: i32,
    pub name: String,
    pub plc_id: i32,
    pub sqlserver_id: i32,
    pub poll_interval_ms: u64,
    #[serde(default)]
    pub associated_plc_ids: Vec<i32>,  // 对于布线业务，关联的PLC ID列表（接收PokayokaCode的其他设备）
    #[serde(default)]
    pub is_barcode_sender: bool,  // 对于布线业务，标识是否为barcode发送设备
}

/// 业务处理器类型
#[derive(Clone)]
pub enum BusinessHandler {
    Gluing(GluingDeviceHandler),
    Wiring(WiringDeviceHandler),
}

/// 业务处理器运行状态
pub struct BusinessHandlerState {
    pub config: BusinessHandlerConfig,
    pub handler: BusinessHandler,
    pub is_running: bool,
    pub stop_signal: Arc<Mutex<bool>>,
}

/// 应用状态
pub struct AppState {
    pub database: Arc<Database>,
    pub plc_connections: Arc<RwLock<HashMap<i32, PlcConnection>>>,
    pub sqlserver_connections: Arc<RwLock<HashMap<i32, SqlServerConnection>>>,
    pub is_logged_in: Arc<Mutex<bool>>,
    pub current_user_role: Arc<Mutex<String>>,  // 当前登录用户的角色
    pub business_handlers: Arc<RwLock<HashMap<i32, BusinessHandlerState>>>,
}

impl AppState {
    pub fn new(database: Database) -> Self {
        Self {
            database: Arc::new(database),
            plc_connections: Arc::new(RwLock::new(HashMap::new())),
            sqlserver_connections: Arc::new(RwLock::new(HashMap::new())),
            is_logged_in: Arc::new(Mutex::new(false)),
            current_user_role: Arc::new(Mutex::new(String::new())),
            business_handlers: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// 获取PLC连接状态
    pub async fn get_plc_status(&self, id: i32) -> ConnectionStatus {
        let connections = self.plc_connections.read().await;
        connections
            .get(&id)
            .map(|conn| conn.status.clone())
            .unwrap_or(ConnectionStatus::Disconnected)
    }

    /// 获取SQL Server连接状态
    pub async fn get_sqlserver_status(&self, id: i32) -> ConnectionStatus {
        let connections = self.sqlserver_connections.read().await;
        connections
            .get(&id)
            .map(|conn| conn.status.clone())
            .unwrap_or(ConnectionStatus::Disconnected)
    }

    /// 检查是否已登录
    pub fn is_logged_in(&self) -> bool {
        *self.is_logged_in.lock().unwrap()
    }

    /// 设置登录状态
    pub fn set_logged_in(&self, status: bool) {
        *self.is_logged_in.lock().unwrap() = status;
    }

    /// 获取当前用户角色
    pub fn get_current_user_role(&self) -> String {
        self.current_user_role.lock().unwrap().clone()
    }

    /// 设置当前用户角色
    pub fn set_current_user_role(&self, role: String) {
        *self.current_user_role.lock().unwrap() = role;
    }

    /// 检查当前用户是否为管理员
    pub fn is_admin(&self) -> bool {
        self.current_user_role.lock().unwrap().as_str() == "admin"
    }
}
