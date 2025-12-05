use anyhow::Result;
use tiberius::{Client, Config, AuthMethod, Row};
use tokio::net::TcpStream;
use tokio_util::compat::{Compat, TokioAsyncWriteCompatExt};

/// SQL Server连接配置
#[derive(Debug, Clone)]
pub struct SqlServerConfig {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub username: String,
    pub password: String,
    pub trust_cert: bool,
}

impl SqlServerConfig {
    /// 创建新的SQL Server配置
    pub fn new(
        host: impl Into<String>,
        port: u16,
        database: impl Into<String>,
        username: impl Into<String>,
        password: impl Into<String>,
    ) -> Self {
        Self {
            host: host.into(),
            port,
            database: database.into(),
            username: username.into(),
            password: password.into(),
            trust_cert: true, // 默认信任证书
        }
    }
}

/// SQL Server管理器
pub struct SqlServerManager {
    client: Option<Client<Compat<TcpStream>>>,
    config: SqlServerConfig,
}

impl SqlServerManager {
    /// 创建新的SQL Server管理器
    pub fn new(config: SqlServerConfig) -> Self {
        Self {
            client: None,
            config,
        }
    }

    /// 连接到SQL Server
    pub async fn connect(&mut self) -> Result<()> {
        let mut config = Config::new();
        config.host(&self.config.host);
        config.port(self.config.port);
        config.database(&self.config.database);
        config.authentication(AuthMethod::sql_server(
            &self.config.username,
            &self.config.password,
        ));
        config.trust_cert(); // 信任自签名证书

        let tcp = TcpStream::connect(config.get_addr()).await?;
        tcp.set_nodelay(true)?;

        let client = Client::connect(config, tcp.compat_write()).await?;

        println!(
            "成功连接到SQL Server: {}:{}/{}",
            self.config.host, self.config.port, self.config.database
        );

        self.client = Some(client);
        Ok(())
    }

    /// 检查是否已连接
    pub fn is_connected(&self) -> bool {
        self.client.is_some()
    }

    /// 验证连接是否有效（通过执行简单查询）
    pub async fn verify_connection(&mut self) -> Result<bool> {
        if !self.is_connected() {
            return Ok(false);
        }

        match self.query("SELECT 1").await {
            Ok(_) => Ok(true),
            Err(_) => {
                // 连接已失效，清除客户端
                self.client = None;
                Ok(false)
            }
        }
    }

    /// 执行SQL查询（返回结果集）
    ///
    /// # 参数
    /// * `query` - SQL查询语句
    pub async fn query(&mut self, query: &str) -> Result<Vec<Row>> {
        let client = self
            .client
            .as_mut()
            .ok_or_else(|| anyhow::anyhow!("未连接到SQL Server"))?;

        let stream = client.query(query, &[]).await?;
        let rows = stream.into_first_result().await?;

        Ok(rows)
    }

    /// 执行SQL命令（不返回结果集）
    ///
    /// # 参数
    /// * `command` - SQL命令（INSERT, UPDATE, DELETE等）
    ///
    /// # 返回
    /// 受影响的行数
    pub async fn execute(&mut self, command: &str) -> Result<u64> {
        let client = self
            .client
            .as_mut()
            .ok_or_else(|| anyhow::anyhow!("未连接到SQL Server"))?;

        let result = client.execute(command, &[]).await?;
        let rows_affected = result.total();

        Ok(rows_affected)
    }

    /// 执行带参数的查询
    pub async fn query_with_params(
        &mut self,
        query: &str,
        params: &[&dyn tiberius::ToSql],
    ) -> Result<Vec<Row>> {
        let client = self
            .client
            .as_mut()
            .ok_or_else(|| anyhow::anyhow!("未连接到SQL Server"))?;

        let stream = client.query(query, params).await?;
        let rows = stream.into_first_result().await?;

        Ok(rows)
    }

    /// 执行带参数的命令
    pub async fn execute_with_params(
        &mut self,
        command: &str,
        params: &[&dyn tiberius::ToSql],
    ) -> Result<u64> {
        let client = self
            .client
            .as_mut()
            .ok_or_else(|| anyhow::anyhow!("未连接到SQL Server"))?;

        let result = client.execute(command, params).await?;
        let rows_affected = result.total();

        Ok(rows_affected)
    }

    /// 开始事务
    pub async fn begin_transaction(&mut self) -> Result<()> {
        self.execute("BEGIN TRANSACTION").await?;
        Ok(())
    }

    /// 提交事务
    pub async fn commit_transaction(&mut self) -> Result<()> {
        self.execute("COMMIT TRANSACTION").await?;
        Ok(())
    }

    /// 回滚事务
    pub async fn rollback_transaction(&mut self) -> Result<()> {
        self.execute("ROLLBACK TRANSACTION").await?;
        Ok(())
    }

    /// 批量插入数据
    pub async fn bulk_insert(
        &mut self,
        table: &str,
        columns: &[&str],
        values: Vec<Vec<String>>,
    ) -> Result<u64> {
        if values.is_empty() {
            return Ok(0);
        }

        let columns_str = columns.join(", ");
        let mut total_affected = 0u64;

        for row_values in values {
            let values_str = row_values
                .iter()
                .map(|v| format!("'{}'", v.replace("'", "''")))
                .collect::<Vec<_>>()
                .join(", ");

            let sql = format!(
                "INSERT INTO {} ({}) VALUES ({})",
                table, columns_str, values_str
            );

            let affected = self.execute(&sql).await?;
            total_affected += affected;
        }

        Ok(total_affected)
    }
}
