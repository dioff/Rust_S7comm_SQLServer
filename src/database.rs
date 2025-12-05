use anyhow::Result;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::{Arc, Mutex};

/// 用户信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: i32,
    pub username: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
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
                password_hash TEXT NOT NULL
            )",
            [],
        )?;

        // PLC配置表
        conn.execute(
            "CREATE TABLE IF NOT EXISTS plc_configs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL,
                ip TEXT NOT NULL,
                rack INTEGER NOT NULL,
                slot INTEGER NOT NULL,
                enabled INTEGER NOT NULL DEFAULT 1
            )",
            [],
        )?;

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

        Ok(())
    }

    /// 初始化默认用户（admin/admin123）
    fn init_default_user(&self) -> Result<()> {
        let conn = self.conn.lock().unwrap();

        // 检查是否已有用户
        let count: i32 = conn.query_row(
            "SELECT COUNT(*) FROM users",
            [],
            |row| row.get(0),
        )?;

        if count == 0 {
            // 创建默认用户
            let password_hash = bcrypt::hash("admin123", bcrypt::DEFAULT_COST)?;
            conn.execute(
                "INSERT INTO users (username, password_hash) VALUES (?1, ?2)",
                params!["admin", password_hash],
            )?;
            println!("创建默认用户: admin / admin123");
        }

        Ok(())
    }

    /// 验证用户登录
    pub fn verify_user(&self, username: &str, password: &str) -> Result<bool> {
        let conn = self.conn.lock().unwrap();

        let password_hash: String = conn.query_row(
            "SELECT password_hash FROM users WHERE username = ?1",
            params![username],
            |row| row.get(0),
        )?;

        Ok(bcrypt::verify(password, &password_hash)?)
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
            "SELECT id, name, ip, rack, slot, enabled FROM plc_configs"
        )?;

        let configs = stmt.query_map([], |row| {
            Ok(PlcConfigDb {
                id: row.get(0)?,
                name: row.get(1)?,
                ip: row.get(2)?,
                rack: row.get(3)?,
                slot: row.get(4)?,
                enabled: row.get::<_, i32>(5)? != 0,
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
                "UPDATE plc_configs SET name = ?1, ip = ?2, rack = ?3, slot = ?4, enabled = ?5 WHERE id = ?6",
                params![config.name, config.ip, config.rack, config.slot, config.enabled as i32, config.id],
            )?;
            Ok(config.id as i64)
        } else {
            // 插入
            conn.execute(
                "INSERT INTO plc_configs (name, ip, rack, slot, enabled) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![config.name, config.ip, config.rack, config.slot, config.enabled as i32],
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
}
