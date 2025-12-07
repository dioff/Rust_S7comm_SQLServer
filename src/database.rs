use anyhow::Result;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::{Arc, Mutex};

/// 用户角色
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum UserRole {
    Admin,  // 管理员
    User,   // 普通用户
}

impl UserRole {
    pub fn from_str(s: &str) -> Self {
        match s {
            "admin" => UserRole::Admin,
            "user" => UserRole::User,
            _ => UserRole::User,
        }
    }

    pub fn to_str(&self) -> &'static str {
        match self {
            UserRole::Admin => "admin",
            UserRole::User => "user",
        }
    }
}

/// 用户信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: i32,
    pub username: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub role: UserRole,
}

/// PLC数据类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PlcDataType {
    Bool,
    Int,        // i16
    Word,       // u16
    DInt,       // i32
    DWord,      // u32
    Real,       // f32
    String,     // ASCII String
    StringGBK,  // GBK String
    WString,    // UTF-16 String
    DTL,        // Date Time Long
}

impl PlcDataType {
    /// 将字符串转换为PlcDataType
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "Bool" => Some(PlcDataType::Bool),
            "Int" => Some(PlcDataType::Int),
            "Word" => Some(PlcDataType::Word),
            "DInt" => Some(PlcDataType::DInt),
            "DWord" => Some(PlcDataType::DWord),
            "Real" => Some(PlcDataType::Real),
            "String" => Some(PlcDataType::String),
            "StringGBK" => Some(PlcDataType::StringGBK),
            "WString" => Some(PlcDataType::WString),
            "DTL" => Some(PlcDataType::DTL),
            _ => None,
        }
    }

    /// 转换为字符串
    pub fn to_str(&self) -> &'static str {
        match self {
            PlcDataType::Bool => "Bool",
            PlcDataType::Int => "Int",
            PlcDataType::Word => "Word",
            PlcDataType::DInt => "DInt",
            PlcDataType::DWord => "DWord",
            PlcDataType::Real => "Real",
            PlcDataType::String => "String",
            PlcDataType::StringGBK => "StringGBK",
            PlcDataType::WString => "WString",
            PlcDataType::DTL => "DTL",
        }
    }

    /// 返回固定大小类型的字节大小
    pub fn byte_size(&self) -> Option<usize> {
        match self {
            PlcDataType::Bool => Some(1),
            PlcDataType::Int | PlcDataType::Word => Some(2),
            PlcDataType::DInt | PlcDataType::DWord | PlcDataType::Real => Some(4),
            PlcDataType::DTL => Some(12),
            _ => None, // 可变长度类型
        }
    }

    /// 返回该类型是否需要max_length
    pub fn requires_length(&self) -> bool {
        matches!(self, PlcDataType::String | PlcDataType::StringGBK | PlcDataType::WString)
    }

    /// 返回该类型是否需要bit_offset
    pub fn requires_bit_offset(&self) -> bool {
        matches!(self, PlcDataType::Bool)
    }
}

/// PLC TAG配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlcTagConfig {
    pub id: i32,
    pub plc_config_id: i32,
    pub tag_name: String,
    pub data_type: PlcDataType,
    pub db_number: i32,
    pub start_address: i32,
    pub bit_offset: Option<u8>,
    pub max_length: Option<i32>,
    pub is_required: bool,
    pub display_order: i32,
    pub description: Option<String>,
}

/// PLC TAG模板
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlcTagTemplate {
    pub tag_name: String,
    #[serde(rename = "default_data_type")]
    pub data_type: PlcDataType,  // 保持字段名为data_type，但序列化时使用default_data_type
    pub default_db: i32,
    pub default_start: i32,
    pub default_bit_offset: Option<u8>,
    pub default_max_length: Option<i32>,
    pub is_required: bool,
    pub description: String,
}

/// PLC配置信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlcConfigDb {
    pub id: i32,
    pub name: String,
    pub ip: String,
    pub rack: i32,
    pub slot: i32,
    pub enabled: bool,
    #[serde(default)]
    pub heartbeat_db: i32,
    #[serde(default)]
    pub heartbeat_byte: i32,
    #[serde(default)]
    pub heartbeat_bit: u8,
    #[serde(default)]
    pub business_type: Option<String>,  // 业务类型："Gluing"、"Wiring"等
    #[serde(default)]
    pub is_barcode_sender: bool,  // 对于布线业务，是否为发送barcode的设备（PLC1）

    // 布线业务地址配置
    #[serde(default)]
    pub wiring_db: i32,                // 布线业务DB块号
    #[serde(default)]
    pub wiring_signal_byte: i32,       // signal字节偏移
    #[serde(default)]
    pub wiring_signal_bit: u8,         // signal位偏移
    #[serde(default)]
    pub wiring_barcode_start: i32,     // barcode起始地址
    #[serde(default)]
    pub wiring_barcode_len: i32,       // barcode长度
    #[serde(default)]
    pub wiring_pokayoka_start: i32,    // PokayokaCode起始地址
    #[serde(default)]
    pub wiring_pokayoka_len: i32,      // PokayokaCode长度
    #[serde(default)]
    pub wiring_time_start: i32,        // Time起始地址
    #[serde(default = "default_wiring_timeout")]
    pub wiring_timeout_seconds: i32,   // 布线业务等待PokayokaCode的超时时间（秒）
}

fn default_wiring_timeout() -> i32 {
    300  // 默认5分钟（300秒）
}

/// SQL Server配置信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SqlServerConfigDb {
    pub id: i32,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub database: String,
    pub username: String,
    pub password: String,
    pub enabled: bool,
}

/// 数据库管理器
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    /// 创建或打开数据库
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let conn = Connection::open(path)?;
        let db = Self {
            conn: Arc::new(Mutex::new(conn)),
        };
        db.init_tables()?;
        db.init_default_user()?;
        Ok(db)
    }

    /// 初始化数据库表
    fn init_tables(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();

        // 用户表
        conn.execute(
            "CREATE TABLE IF NOT EXISTS users (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                username TEXT NOT NULL UNIQUE,
                password_hash TEXT NOT NULL,
                role TEXT NOT NULL DEFAULT 'user'
            )",
            [],
        )?;

        // 为已存在的表添加role字段（如果不存在）
        let _ = conn.execute(
            "ALTER TABLE users ADD COLUMN role TEXT NOT NULL DEFAULT 'user'",
            [],
        );

        // PLC配置表
        conn.execute(
            "CREATE TABLE IF NOT EXISTS plc_configs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                ip TEXT NOT NULL,
                rack INTEGER NOT NULL,
                slot INTEGER NOT NULL,
                enabled INTEGER NOT NULL DEFAULT 1,
                heartbeat_db INTEGER NOT NULL DEFAULT 0,
                heartbeat_byte INTEGER NOT NULL DEFAULT 0,
                heartbeat_bit INTEGER NOT NULL DEFAULT 0,
                business_type TEXT,
                is_barcode_sender INTEGER NOT NULL DEFAULT 0
            )",
            [],
        )?;

        // 为已存在的表添加心跳字段（如果不存在）
        let _ = conn.execute(
            "ALTER TABLE plc_configs ADD COLUMN heartbeat_db INTEGER NOT NULL DEFAULT 0",
            [],
        );
        let _ = conn.execute(
            "ALTER TABLE plc_configs ADD COLUMN heartbeat_byte INTEGER NOT NULL DEFAULT 0",
            [],
        );
        let _ = conn.execute(
            "ALTER TABLE plc_configs ADD COLUMN heartbeat_bit INTEGER NOT NULL DEFAULT 0",
            [],
        );
        // 添加业务类型字段
        let _ = conn.execute(
            "ALTER TABLE plc_configs ADD COLUMN business_type TEXT",
            [],
        );
        // 添加is_barcode_sender字段
        let _ = conn.execute(
            "ALTER TABLE plc_configs ADD COLUMN is_barcode_sender INTEGER NOT NULL DEFAULT 0",
            [],
        );
        // 添加布线业务地址配置字段
        let _ = conn.execute("ALTER TABLE plc_configs ADD COLUMN wiring_db INTEGER NOT NULL DEFAULT 0", []);
        let _ = conn.execute("ALTER TABLE plc_configs ADD COLUMN wiring_signal_byte INTEGER NOT NULL DEFAULT 0", []);
        let _ = conn.execute("ALTER TABLE plc_configs ADD COLUMN wiring_signal_bit INTEGER NOT NULL DEFAULT 0", []);
        let _ = conn.execute("ALTER TABLE plc_configs ADD COLUMN wiring_barcode_start INTEGER NOT NULL DEFAULT 0", []);
        let _ = conn.execute("ALTER TABLE plc_configs ADD COLUMN wiring_barcode_len INTEGER NOT NULL DEFAULT 0", []);
        let _ = conn.execute("ALTER TABLE plc_configs ADD COLUMN wiring_pokayoka_start INTEGER NOT NULL DEFAULT 0", []);
        let _ = conn.execute("ALTER TABLE plc_configs ADD COLUMN wiring_pokayoka_len INTEGER NOT NULL DEFAULT 0", []);
        let _ = conn.execute("ALTER TABLE plc_configs ADD COLUMN wiring_time_start INTEGER NOT NULL DEFAULT 0", []);
        let _ = conn.execute("ALTER TABLE plc_configs ADD COLUMN wiring_timeout_seconds INTEGER NOT NULL DEFAULT 300", []);

        // SQL Server配置表
        conn.execute(
            "CREATE TABLE IF NOT EXISTS sqlserver_configs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                host TEXT NOT NULL,
                port INTEGER NOT NULL,
                database TEXT NOT NULL,
                username TEXT NOT NULL,
                password TEXT NOT NULL,
                enabled INTEGER NOT NULL DEFAULT 1
            )",
            [],
        )?;

        // 涂胶设备操作日志表
        conn.execute(
            "CREATE TABLE IF NOT EXISTS gluing_operation_logs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                dev_id TEXT NOT NULL,
                barcode TEXT NOT NULL,
                weight REAL NOT NULL,
                result INTEGER NOT NULL,
                operation_time TEXT NOT NULL,
                success INTEGER NOT NULL,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP
            )",
            [],
        )?;

        // 布线设备操作日志表
        conn.execute(
            "CREATE TABLE IF NOT EXISTS wiring_operation_logs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                dev_id TEXT NOT NULL,
                barcode TEXT NOT NULL,
                pokayoka_code TEXT NOT NULL,
                operation_time TEXT NOT NULL,
                success INTEGER NOT NULL,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP
            )",
            [],
        )?;

        // PLC TAG配置表
        conn.execute(
            "CREATE TABLE IF NOT EXISTS plc_tags (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                plc_config_id INTEGER NOT NULL,
                tag_name TEXT NOT NULL,
                data_type TEXT NOT NULL,
                db_number INTEGER NOT NULL,
                start_address INTEGER NOT NULL,
                bit_offset INTEGER DEFAULT NULL,
                max_length INTEGER DEFAULT NULL,
                is_required INTEGER NOT NULL DEFAULT 1,
                display_order INTEGER NOT NULL DEFAULT 0,
                description TEXT,
                FOREIGN KEY (plc_config_id) REFERENCES plc_configs(id) ON DELETE CASCADE,
                UNIQUE(plc_config_id, tag_name)
            )",
            [],
        )?;

        // 为plc_tags表创建索引
        let _ = conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_plc_tags_config ON plc_tags(plc_config_id)",
            [],
        );

        Ok(())
    }

    /// 初始化默认用户（admin/admin123, user/123456）
    fn init_default_user(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();

        // 检查是否已有用户
        let count: i32 = conn.query_row(
            "SELECT COUNT(*) FROM users",
            [],
            |row| row.get(0),
        )?;

        if count == 0 {
            // 创建默认管理员账户
            let admin_password_hash = bcrypt::hash("admin123", bcrypt::DEFAULT_COST)?;
            conn.execute(
                "INSERT INTO users (username, password_hash, role) VALUES (?1, ?2, ?3)",
                params!["admin", admin_password_hash, "admin"],
            )?;

            // 创建默认用户账户
            let user_password_hash = bcrypt::hash("123456", bcrypt::DEFAULT_COST)?;
            conn.execute(
                "INSERT INTO users (username, password_hash, role) VALUES (?1, ?2, ?3)",
                params!["user", user_password_hash, "user"],
            )?;
        } else {
            // 如果已有用户但没有role字段值，更新admin用户的角色
            let _ = conn.execute(
                "UPDATE users SET role = 'admin' WHERE username = 'admin' AND (role IS NULL OR role = '')",
                [],
            );
        }

        Ok(())
    }

    /// 验证用户登录，返回用户信息
    pub fn verify_user(&self, username: &str, password: &str) -> Result<Option<User>> {
        let conn = self.conn.lock().unwrap();

        let result = conn.query_row(
            "SELECT id, username, password_hash, role FROM users WHERE username = ?1",
            params![username],
            |row| {
                Ok((
                    row.get::<_, i32>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                ))
            },
        );

        match result {
            Ok((id, username, password_hash, role)) => {
                if bcrypt::verify(password, &password_hash)? {
                    Ok(Some(User {
                        id,
                        username,
                        password_hash,
                        role: UserRole::from_str(&role),
                    }))
                } else {
                    Ok(None)
                }
            }
            Err(_) => Ok(None),
        }
    }

    /// 更新用户密码
    pub fn update_password(&self, username: &str, new_password: &str) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let password_hash = bcrypt::hash(new_password, bcrypt::DEFAULT_COST)?;

        conn.execute(
            "UPDATE users SET password_hash = ?1 WHERE username = ?2",
            params![password_hash, username],
        )?;

        Ok(())
    }

    /// 获取所有PLC配置
    pub fn get_plc_configs(&self) -> Result<Vec<PlcConfigDb>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, name, ip, rack, slot, enabled, heartbeat_db, heartbeat_byte, heartbeat_bit, business_type, is_barcode_sender, \
             wiring_db, wiring_signal_byte, wiring_signal_bit, wiring_barcode_start, wiring_barcode_len, \
             wiring_pokayoka_start, wiring_pokayoka_len, wiring_time_start, wiring_timeout_seconds \
             FROM plc_configs"
        )?;

        let configs = stmt.query_map([], |row| {
            Ok(PlcConfigDb {
                id: row.get(0)?,
                name: row.get(1)?,
                ip: row.get(2)?,
                rack: row.get(3)?,
                slot: row.get(4)?,
                enabled: row.get::<_, i32>(5)? != 0,
                heartbeat_db: row.get(6)?,
                heartbeat_byte: row.get(7)?,
                heartbeat_bit: row.get::<_, i32>(8)? as u8,
                business_type: row.get(9).ok(),
                is_barcode_sender: row.get::<_, i32>(10).unwrap_or(0) != 0,
                wiring_db: row.get(11).unwrap_or(0),
                wiring_signal_byte: row.get(12).unwrap_or(0),
                wiring_signal_bit: row.get::<_, i32>(13).unwrap_or(0) as u8,
                wiring_barcode_start: row.get(14).unwrap_or(0),
                wiring_barcode_len: row.get(15).unwrap_or(0),
                wiring_pokayoka_start: row.get(16).unwrap_or(0),
                wiring_pokayoka_len: row.get(17).unwrap_or(0),
                wiring_time_start: row.get(18).unwrap_or(0),
                wiring_timeout_seconds: row.get(19).unwrap_or(300),
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

        Ok(configs)
    }

    /// 保存PLC配置
    pub fn save_plc_config(&self, config: &PlcConfigDb) -> Result<i64> {
        let conn = self.conn.lock().unwrap();

        if config.id > 0 {
            // 更新
            conn.execute(
                "UPDATE plc_configs SET name = ?1, ip = ?2, rack = ?3, slot = ?4, enabled = ?5, heartbeat_db = ?6, heartbeat_byte = ?7, heartbeat_bit = ?8, business_type = ?9, is_barcode_sender = ?10, \
                 wiring_db = ?11, wiring_signal_byte = ?12, wiring_signal_bit = ?13, wiring_barcode_start = ?14, wiring_barcode_len = ?15, \
                 wiring_pokayoka_start = ?16, wiring_pokayoka_len = ?17, wiring_time_start = ?18, wiring_timeout_seconds = ?19 \
                 WHERE id = ?20",
                params![
                    config.name, config.ip, config.rack, config.slot, config.enabled as i32,
                    config.heartbeat_db, config.heartbeat_byte, config.heartbeat_bit as i32,
                    config.business_type, config.is_barcode_sender as i32,
                    config.wiring_db, config.wiring_signal_byte, config.wiring_signal_bit as i32,
                    config.wiring_barcode_start, config.wiring_barcode_len,
                    config.wiring_pokayoka_start, config.wiring_pokayoka_len, config.wiring_time_start,
                    config.wiring_timeout_seconds,
                    config.id
                ],
            )?;
            Ok(config.id as i64)
        } else {
            // 插入
            conn.execute(
                "INSERT INTO plc_configs (name, ip, rack, slot, enabled, heartbeat_db, heartbeat_byte, heartbeat_bit, business_type, is_barcode_sender, \
                 wiring_db, wiring_signal_byte, wiring_signal_bit, wiring_barcode_start, wiring_barcode_len, \
                 wiring_pokayoka_start, wiring_pokayoka_len, wiring_time_start, wiring_timeout_seconds) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)",
                params![
                    config.name, config.ip, config.rack, config.slot, config.enabled as i32,
                    config.heartbeat_db, config.heartbeat_byte, config.heartbeat_bit as i32,
                    config.business_type, config.is_barcode_sender as i32,
                    config.wiring_db, config.wiring_signal_byte, config.wiring_signal_bit as i32,
                    config.wiring_barcode_start, config.wiring_barcode_len,
                    config.wiring_pokayoka_start, config.wiring_pokayoka_len, config.wiring_time_start,
                    config.wiring_timeout_seconds
                ],
            )?;
            Ok(conn.last_insert_rowid())
        }
    }

    /// 删除PLC配置
    pub fn delete_plc_config(&self, id: i32) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM plc_configs WHERE id = ?1", params![id])?;
        Ok(())
    }

    /// 获取所有SQL Server配置
    pub fn get_sqlserver_configs(&self) -> Result<Vec<SqlServerConfigDb>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, name, host, port, database, username, password, enabled FROM sqlserver_configs"
        )?;

        let configs = stmt.query_map([], |row| {
            Ok(SqlServerConfigDb {
                id: row.get(0)?,
                name: row.get(1)?,
                host: row.get(2)?,
                port: row.get::<_, i32>(3)? as u16,
                database: row.get(4)?,
                username: row.get(5)?,
                password: row.get(6)?,
                enabled: row.get::<_, i32>(7)? != 0,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

        Ok(configs)
    }

    /// 保存SQL Server配置
    pub fn save_sqlserver_config(&self, config: &SqlServerConfigDb) -> Result<i64> {
        let conn = self.conn.lock().unwrap();

        if config.id > 0 {
            // 更新
            conn.execute(
                "UPDATE sqlserver_configs SET name = ?1, host = ?2, port = ?3, database = ?4, username = ?5, password = ?6, enabled = ?7 WHERE id = ?8",
                params![config.name, config.host, config.port as i32, config.database, config.username, config.password, config.enabled as i32, config.id],
            )?;
            Ok(config.id as i64)
        } else {
            // 插入
            conn.execute(
                "INSERT INTO sqlserver_configs (name, host, port, database, username, password, enabled) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![config.name, config.host, config.port as i32, config.database, config.username, config.password, config.enabled as i32],
            )?;
            Ok(conn.last_insert_rowid())
        }
    }

    /// 删除SQL Server配置
    pub fn delete_sqlserver_config(&self, id: i32) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM sqlserver_configs WHERE id = ?1", params![id])?;
        Ok(())
    }

    /// 记录涂胶设备操作日志
    pub fn log_gluing_operation(
        &self,
        dev_id: &str,
        barcode: &str,
        weight: f32,
        result: i32,
        operation_time: &chrono::NaiveDateTime,
        success: bool,
    ) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let time_str = operation_time.format("%Y-%m-%d %H:%M:%S").to_string();

        conn.execute(
            "INSERT INTO gluing_operation_logs (dev_id, barcode, weight, result, operation_time, success) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![dev_id, barcode, weight, result, time_str, success as i32],
        )?;

        Ok(())
    }

    /// 获取涂胶设备操作日志
    pub fn get_gluing_logs(&self, limit: Option<i32>, offset: Option<i32>) -> Result<Vec<GluingOperationLog>> {
        let conn = self.conn.lock().unwrap();
        let query = match (limit, offset) {
            (Some(limit), Some(offset)) => {
                format!("SELECT id, dev_id, barcode, weight, result, operation_time, success, created_at FROM gluing_operation_logs ORDER BY id DESC LIMIT {} OFFSET {}", limit, offset)
            }
            (Some(limit), None) => {
                format!("SELECT id, dev_id, barcode, weight, result, operation_time, success, created_at FROM gluing_operation_logs ORDER BY id DESC LIMIT {}", limit)
            }
            (None, Some(offset)) => {
                format!("SELECT id, dev_id, barcode, weight, result, operation_time, success, created_at FROM gluing_operation_logs ORDER BY id DESC OFFSET {}", offset)
            }
            (None, None) => {
                "SELECT id, dev_id, barcode, weight, result, operation_time, success, created_at FROM gluing_operation_logs ORDER BY id DESC".to_string()
            }
        };

        let mut stmt = conn.prepare(&query)?;

        let logs = stmt.query_map([], |row| {
            Ok(GluingOperationLog {
                id: row.get(0)?,
                dev_id: row.get(1)?,
                barcode: row.get(2)?,
                weight: row.get(3)?,
                result: row.get(4)?,
                operation_time: row.get(5)?,
                success: row.get::<_, i32>(6)? != 0,
                created_at: row.get(7)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

        Ok(logs)
    }

    /// 获取涂胶设备操作日志总数
    pub fn get_gluing_logs_count(&self) -> Result<i32> {
        let conn = self.conn.lock().unwrap();
        let count: i32 = conn.query_row(
            "SELECT COUNT(*) FROM gluing_operation_logs",
            [],
            |row| row.get(0),
        )?;
        Ok(count)
    }

    /// 根据检索条件获取涂胶设备操作日志
    pub fn search_gluing_logs(
        &self,
        start_time: Option<String>,
        end_time: Option<String>,
        barcode: Option<String>,
        result: Option<i32>,
        upload_status: Option<bool>,
        limit: Option<i32>,
        offset: Option<i32>,
    ) -> Result<Vec<GluingOperationLog>> {
        let conn = self.conn.lock().unwrap();

        let mut query = "SELECT id, dev_id, barcode, weight, result, operation_time, success, created_at FROM gluing_operation_logs WHERE 1=1".to_string();
        let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

        if let Some(st) = start_time {
            query.push_str(" AND operation_time >= ?");
            params.push(Box::new(st));
        }

        if let Some(et) = end_time {
            query.push_str(" AND operation_time <= ?");
            params.push(Box::new(et));
        }

        if let Some(bc) = barcode {
            query.push_str(" AND barcode LIKE ?");
            params.push(Box::new(format!("%{}%", bc)));
        }

        if let Some(r) = result {
            query.push_str(" AND result = ?");
            params.push(Box::new(r));
        }

        if let Some(us) = upload_status {
            query.push_str(" AND success = ?");
            params.push(Box::new(if us { 1 } else { 0 }));
        }

        query.push_str(" ORDER BY id DESC");

        if let Some(l) = limit {
            query.push_str(&format!(" LIMIT {}", l));
        }

        if let Some(o) = offset {
            query.push_str(&format!(" OFFSET {}", o));
        }

        let mut stmt = conn.prepare(&query)?;
        let params_refs: Vec<&dyn rusqlite::ToSql> = params.iter().map(|p| p.as_ref()).collect();

        let logs = stmt.query_map(params_refs.as_slice(), |row| {
            Ok(GluingOperationLog {
                id: row.get(0)?,
                dev_id: row.get(1)?,
                barcode: row.get(2)?,
                weight: row.get(3)?,
                result: row.get(4)?,
                operation_time: row.get(5)?,
                success: row.get::<_, i32>(6)? != 0,
                created_at: row.get(7)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

        Ok(logs)
    }

    /// 根据检索条件获取涂胶设备操作日志总数
    pub fn search_gluing_logs_count(
        &self,
        start_time: Option<String>,
        end_time: Option<String>,
        barcode: Option<String>,
        result: Option<i32>,
        upload_status: Option<bool>,
    ) -> Result<i32> {
        let conn = self.conn.lock().unwrap();

        let mut query = "SELECT COUNT(*) FROM gluing_operation_logs WHERE 1=1".to_string();
        let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

        if let Some(st) = start_time {
            query.push_str(" AND operation_time >= ?");
            params.push(Box::new(st));
        }

        if let Some(et) = end_time {
            query.push_str(" AND operation_time <= ?");
            params.push(Box::new(et));
        }

        if let Some(bc) = barcode {
            query.push_str(" AND barcode LIKE ?");
            params.push(Box::new(format!("%{}%", bc)));
        }

        if let Some(r) = result {
            query.push_str(" AND result = ?");
            params.push(Box::new(r));
        }

        if let Some(us) = upload_status {
            query.push_str(" AND success = ?");
            params.push(Box::new(if us { 1 } else { 0 }));
        }

        let mut stmt = conn.prepare(&query)?;
        let params_refs: Vec<&dyn rusqlite::ToSql> = params.iter().map(|p| p.as_ref()).collect();

        let count: i32 = stmt.query_row(params_refs.as_slice(), |row| row.get(0))?;
        Ok(count)
    }


    /// 记录布线设备操作日志
    pub fn log_wiring_operation(
        &self,
        dev_id: &str,
        barcode: &str,
        pokayoka_code: &str,
        operation_time: &chrono::NaiveDateTime,
        success: bool,
    ) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        let time_str = operation_time.format("%Y-%m-%d %H:%M:%S").to_string();

        conn.execute(
            "INSERT INTO wiring_operation_logs (dev_id, barcode, pokayoka_code, operation_time, success) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![dev_id, barcode, pokayoka_code, time_str, success as i32],
        )?;

        Ok(())
    }

    /// 获取布线设备操作日志
    pub fn get_wiring_logs(&self, limit: Option<i32>, offset: Option<i32>) -> Result<Vec<WiringOperationLog>> {
        let conn = self.conn.lock().unwrap();
        let query = match (limit, offset) {
            (Some(limit), Some(offset)) => {
                format!("SELECT id, dev_id, barcode, pokayoka_code, operation_time, success, created_at FROM wiring_operation_logs ORDER BY id DESC LIMIT {} OFFSET {}", limit, offset)
            }
            (Some(limit), None) => {
                format!("SELECT id, dev_id, barcode, pokayoka_code, operation_time, success, created_at FROM wiring_operation_logs ORDER BY id DESC LIMIT {}", limit)
            }
            (None, Some(offset)) => {
                format!("SELECT id, dev_id, barcode, pokayoka_code, operation_time, success, created_at FROM wiring_operation_logs ORDER BY id DESC OFFSET {}", offset)
            }
            (None, None) => {
                "SELECT id, dev_id, barcode, pokayoka_code, operation_time, success, created_at FROM wiring_operation_logs ORDER BY id DESC".to_string()
            }
        };

        let mut stmt = conn.prepare(&query)?;

        let logs = stmt.query_map([], |row| {
            Ok(WiringOperationLog {
                id: row.get(0)?,
                dev_id: row.get(1)?,
                barcode: row.get(2)?,
                pokayoka_code: row.get(3)?,
                operation_time: row.get(4)?,
                success: row.get::<_, i32>(5)? != 0,
                created_at: row.get(6)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

        Ok(logs)
    }

    /// 获取布线设备操作日志总数
    pub fn get_wiring_logs_count(&self) -> Result<i32> {
        let conn = self.conn.lock().unwrap();
        let count: i32 = conn.query_row(
            "SELECT COUNT(*) FROM wiring_operation_logs",
            [],
            |row| row.get(0),
        )?;
        Ok(count)
    }

    /// 根据检索条件获取布线设备操作日志
    pub fn search_wiring_logs(
        &self,
        start_time: Option<String>,
        end_time: Option<String>,
        barcode: Option<String>,
        pokayoka_code: Option<String>,
        upload_status: Option<bool>,
        limit: Option<i32>,
        offset: Option<i32>,
    ) -> Result<Vec<WiringOperationLog>> {
        let conn = self.conn.lock().unwrap();

        let mut query = "SELECT id, dev_id, barcode, pokayoka_code, operation_time, success, created_at FROM wiring_operation_logs WHERE 1=1".to_string();
        let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

        if let Some(st) = start_time {
            query.push_str(" AND operation_time >= ?");
            params.push(Box::new(st));
        }

        if let Some(et) = end_time {
            query.push_str(" AND operation_time <= ?");
            params.push(Box::new(et));
        }

        if let Some(bc) = barcode {
            query.push_str(" AND barcode LIKE ?");
            params.push(Box::new(format!("%{}%", bc)));
        }

        if let Some(pc) = pokayoka_code {
            query.push_str(" AND pokayoka_code LIKE ?");
            params.push(Box::new(format!("%{}%", pc)));
        }

        if let Some(us) = upload_status {
            query.push_str(" AND success = ?");
            params.push(Box::new(if us { 1 } else { 0 }));
        }

        query.push_str(" ORDER BY id DESC");

        if let Some(l) = limit {
            query.push_str(&format!(" LIMIT {}", l));
        }

        if let Some(o) = offset {
            query.push_str(&format!(" OFFSET {}", o));
        }

        let mut stmt = conn.prepare(&query)?;
        let params_refs: Vec<&dyn rusqlite::ToSql> = params.iter().map(|p| p.as_ref()).collect();

        let logs = stmt.query_map(params_refs.as_slice(), |row| {
            Ok(WiringOperationLog {
                id: row.get(0)?,
                dev_id: row.get(1)?,
                barcode: row.get(2)?,
                pokayoka_code: row.get(3)?,
                operation_time: row.get(4)?,
                success: row.get::<_, i32>(5)? != 0,
                created_at: row.get(6)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

        Ok(logs)
    }

    /// 根据检索条件获取布线设备操作日志总数
    pub fn search_wiring_logs_count(
        &self,
        start_time: Option<String>,
        end_time: Option<String>,
        barcode: Option<String>,
        pokayoka_code: Option<String>,
        upload_status: Option<bool>,
    ) -> Result<i32> {
        let conn = self.conn.lock().unwrap();

        let mut query = "SELECT COUNT(*) FROM wiring_operation_logs WHERE 1=1".to_string();
        let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

        if let Some(st) = start_time {
            query.push_str(" AND operation_time >= ?");
            params.push(Box::new(st));
        }

        if let Some(et) = end_time {
            query.push_str(" AND operation_time <= ?");
            params.push(Box::new(et));
        }

        if let Some(bc) = barcode {
            query.push_str(" AND barcode LIKE ?");
            params.push(Box::new(format!("%{}%", bc)));
        }

        if let Some(pc) = pokayoka_code {
            query.push_str(" AND pokayoka_code LIKE ?");
            params.push(Box::new(format!("%{}%", pc)));
        }

        if let Some(us) = upload_status {
            query.push_str(" AND success = ?");
            params.push(Box::new(if us { 1 } else { 0 }));
        }

        let mut stmt = conn.prepare(&query)?;
        let params_refs: Vec<&dyn rusqlite::ToSql> = params.iter().map(|p| p.as_ref()).collect();

        let count: i32 = stmt.query_row(params_refs.as_slice(), |row| row.get(0))?;
        Ok(count)
    }

    /// 获取PLC的所有TAG配置
    pub fn get_plc_tags(&self, plc_config_id: i32) -> Result<Vec<PlcTagConfig>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, plc_config_id, tag_name, data_type, db_number, start_address, bit_offset, max_length, is_required, display_order, description \
             FROM plc_tags WHERE plc_config_id = ? ORDER BY display_order, id"
        )?;

        let tags = stmt.query_map([plc_config_id], |row| {
            let data_type_str: String = row.get(3)?;
            let data_type = PlcDataType::from_str(&data_type_str)
                .ok_or_else(|| rusqlite::Error::InvalidQuery)?;

            Ok(PlcTagConfig {
                id: row.get(0)?,
                plc_config_id: row.get(1)?,
                tag_name: row.get(2)?,
                data_type,
                db_number: row.get(4)?,
                start_address: row.get(5)?,
                bit_offset: row.get::<_, Option<i32>>(6)?.map(|v| v as u8),
                max_length: row.get(7)?,
                is_required: row.get::<_, i32>(8)? != 0,
                display_order: row.get(9)?,
                description: row.get(10)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

        Ok(tags)
    }

    /// 根据名称获取TAG配置
    pub fn get_plc_tag_by_name(&self, plc_config_id: i32, tag_name: &str) -> Result<Option<PlcTagConfig>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, plc_config_id, tag_name, data_type, db_number, start_address, bit_offset, max_length, is_required, display_order, description \
             FROM plc_tags WHERE plc_config_id = ? AND tag_name = ?"
        )?;

        let result = stmt.query_row([plc_config_id.to_string(), tag_name.to_string()], |row| {
            let data_type_str: String = row.get(3)?;
            let data_type = PlcDataType::from_str(&data_type_str)
                .ok_or_else(|| rusqlite::Error::InvalidQuery)?;

            Ok(PlcTagConfig {
                id: row.get(0)?,
                plc_config_id: row.get(1)?,
                tag_name: row.get(2)?,
                data_type,
                db_number: row.get(4)?,
                start_address: row.get(5)?,
                bit_offset: row.get::<_, Option<i32>>(6)?.map(|v| v as u8),
                max_length: row.get(7)?,
                is_required: row.get::<_, i32>(8)? != 0,
                display_order: row.get(9)?,
                description: row.get(10)?,
            })
        });

        match result {
            Ok(tag) => Ok(Some(tag)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// 保存或更新TAG配置
    pub fn save_plc_tag(&self, tag: &PlcTagConfig) -> Result<i64> {
        let conn = self.conn.lock().unwrap();
        let data_type_str = tag.data_type.to_str();

        if tag.id > 0 {
            // 更新
            conn.execute(
                "UPDATE plc_tags SET plc_config_id = ?, tag_name = ?, data_type = ?, db_number = ?, start_address = ?, \
                 bit_offset = ?, max_length = ?, is_required = ?, display_order = ?, description = ? \
                 WHERE id = ?",
                params![
                    tag.plc_config_id,
                    tag.tag_name,
                    data_type_str,
                    tag.db_number,
                    tag.start_address,
                    tag.bit_offset.map(|v| v as i32),
                    tag.max_length,
                    tag.is_required as i32,
                    tag.display_order,
                    tag.description,
                    tag.id
                ],
            )?;
            Ok(tag.id as i64)
        } else {
            // 插入
            conn.execute(
                "INSERT INTO plc_tags (plc_config_id, tag_name, data_type, db_number, start_address, bit_offset, max_length, is_required, display_order, description) \
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                params![
                    tag.plc_config_id,
                    tag.tag_name,
                    data_type_str,
                    tag.db_number,
                    tag.start_address,
                    tag.bit_offset.map(|v| v as i32),
                    tag.max_length,
                    tag.is_required as i32,
                    tag.display_order,
                    tag.description
                ],
            )?;
            Ok(conn.last_insert_rowid())
        }
    }

    /// 删除TAG配置
    pub fn delete_plc_tag(&self, id: i32) -> Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM plc_tags WHERE id = ?", params![id])?;
        Ok(())
    }

    /// 初始化默认TAG配置
    pub fn initialize_default_tags(&self, plc_config_id: i32, templates: Vec<PlcTagTemplate>) -> Result<()> {
        for (order, template) in templates.iter().enumerate() {
            let tag = PlcTagConfig {
                id: 0,
                plc_config_id,
                tag_name: template.tag_name.clone(),
                data_type: template.data_type.clone(),
                db_number: template.default_db,
                start_address: template.default_start,
                bit_offset: template.default_bit_offset,
                max_length: template.default_max_length,
                is_required: template.is_required,
                display_order: order as i32,
                description: Some(template.description.clone()),
            };
            self.save_plc_tag(&tag)?;
        }
        Ok(())
    }
}

/// 涂胶设备操作日志
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GluingOperationLog {
    pub id: i32,
    pub dev_id: String,
    pub barcode: String,
    pub weight: f32,
    pub result: i32,
    pub operation_time: String,
    pub success: bool,
    pub created_at: String,
}

/// 布线设备操作日志
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WiringOperationLog {
    pub id: i32,
    pub dev_id: String,
    pub barcode: String,
    pub pokayoka_code: String,
    pub operation_time: String,
    pub success: bool,
    pub created_at: String,
}
