use crate::database::Database;
use crate::plc::PlcManager;
use crate::sqlserver::SqlServerManager;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::sync::RwLock;

/// 连接状态
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConnectionStatus {
    Disconnected,
    Connecting,
    Connected,
    Error(String),
}

/// PLC连接信息
pub struct PlcConnection {
    pub manager: PlcManager,
    pub status: ConnectionStatus,
}

/// SQL Server连接信息
pub struct SqlServerConnection {
    pub manager: SqlServerManager,
    pub status: ConnectionStatus,
}

/// 应用状态
pub struct AppState {
    pub database: Arc<Database>,
    pub plc_connections: Arc<RwLock<HashMap<i32, PlcConnection>>>,
    pub sqlserver_connections: Arc<RwLock<HashMap<i32, SqlServerConnection>>>,
    pub is_logged_in: Arc<Mutex<bool>>,
}

impl AppState {
    pub fn new(database: Database) -> Self {
        Self {
            database: Arc::new(database),
            plc_connections: Arc::new(RwLock::new(HashMap::new())),
            sqlserver_connections: Arc::new(RwLock::new(HashMap::new())),
            is_logged_in: Arc::new(Mutex::new(false)),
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
}
