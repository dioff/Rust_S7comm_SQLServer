use anyhow::Result;
use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use crate::plc::PlcManager;
use crate::sqlserver::SqlServerManager;
use crate::database::Database;

/// 业务类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum BusinessType {
    Gluing,  // 涂胶
    Wiring,  // 布线
    // 未来可以添加更多业务类型
    // Welding,  // 焊接
    // Assembly, // 装配
}

impl BusinessType {
    /// 获取业务类型的默认PLC地址配置
    pub fn get_default_plc_config(&self) -> PlcAddressConfig {
        match self {
            BusinessType::Gluing => PlcAddressConfig {
                db_number: 3,
                signal_byte: 12,
                signal_bit: 0,
                barcode_start: 18,
                barcode_max_len: 225,
                heavy_glue_start: 14,
                result_start: 280,
                time_start: 0,
            },
            BusinessType::Wiring => PlcAddressConfig {
                db_number: 3,
                signal_byte: 12,
                signal_bit: 0,
                barcode_start: 18,
                barcode_max_len: 225,
                heavy_glue_start: 0,  // 布线设备不需要此字段
                result_start: 0,       // 布线设备不需要此字段
                time_start: 0,
            },
        }
    }

    /// 获取业务类型的显示名称
    pub fn display_name(&self) -> &str {
        match self {
            BusinessType::Gluing => "涂胶",
            BusinessType::Wiring => "布线",
        }
    }
}

/// 涂胶设备PLC数据结构
#[derive(Debug, Clone)]
pub struct GluingDeviceData {
    pub signal: bool,
    pub barcode: String,
    pub heavy_glue: f32,
    pub result: i32,
    pub time: NaiveDateTime,
}

/// PLC数据地址配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlcAddressConfig {
    pub db_number: i32,
    pub signal_byte: i32,
    pub signal_bit: u8,
    pub barcode_start: i32,
    pub barcode_max_len: usize,
    pub heavy_glue_start: i32,
    pub result_start: i32,
    pub time_start: i32,
}

impl Default for PlcAddressConfig {
    fn default() -> Self {
        Self {
            db_number: 3,
            signal_byte: 12,
            signal_bit: 0,
            barcode_start: 18,
            barcode_max_len: 225,
            heavy_glue_start: 14,
            result_start: 280,
            time_start: 0,
        }
    }
}

/// 涂胶设备业务逻辑处理器
#[derive(Clone)]
pub struct GluingDeviceHandler {
    plc_config: PlcAddressConfig,
}

impl GluingDeviceHandler {
    /// 创建新的涂胶设备处理器
    pub fn new(plc_config: PlcAddressConfig) -> Self {
        Self {
            plc_config,
        }
    }

    /// 从PLC读取涂胶设备数据
    pub fn read_data_from_plc(&self, plc: &PlcManager) -> Result<GluingDeviceData> {
        let db = self.plc_config.db_number;

        // 读取signal位
        let signal = plc.read_bool(db, self.plc_config.signal_byte, self.plc_config.signal_bit)?;

        // 读取barcode (字符串)
        let barcode = plc.read_string(db, self.plc_config.barcode_start, self.plc_config.barcode_max_len)?;

        // 读取heavyGlue (Real - 浮点数)
        let heavy_glue = plc.read_real(db, self.plc_config.heavy_glue_start)?;

        // 读取Result (Int - 整数)
        let result = plc.read_int(db, self.plc_config.result_start)? as i32;

        // 读取Time (DTL - 日期时间)
        let time = plc.read_dtl(db, self.plc_config.time_start)?;

        Ok(GluingDeviceData {
            signal,
            barcode,
            heavy_glue,
            result,
            time,
        })
    }

    /// 检查signal是否为True
    pub fn check_signal(&self, plc: &PlcManager) -> Result<bool> {
        let signal = plc.read_bool(
            self.plc_config.db_number,
            self.plc_config.signal_byte,
            self.plc_config.signal_bit,
        )?;

        // 添加调试日志（只在signal为True时输出，避免日志过多）
        if signal {
            println!("[涂胶设备] 检测到signal=True (DB{}.DBX{}.{})",
                self.plc_config.db_number,
                self.plc_config.signal_byte,
                self.plc_config.signal_bit
            );
        }

        Ok(signal)
    }

    /// 重置signal为False
    pub fn reset_signal(&self, plc: &PlcManager) -> Result<()> {
        plc.write_bool(
            self.plc_config.db_number,
            self.plc_config.signal_byte,
            self.plc_config.signal_bit,
            false,
        )
    }

    /// 插入数据到SQL Server（中间表通讯）
    pub async fn insert_to_sqlserver(
        &self,
        sql: &mut SqlServerManager,
        data: &GluingDeviceData,
    ) -> Result<()> {
        // 格式化时间为 DATETIME2(3) - 精确到毫秒
        let time_str = data.time.format("%Y-%m-%d %H:%M:%S%.3f").to_string();

        // 中间表通讯 - 只上传4个必要字段，其他字段由数据库默认值或MES系统填充
        // Data: VARCHAR(10) - PLC的result字段（字符串） ✓ 上传
        // Barcode: VARCHAR(50) - 条码（字符串） ✓ 上传
        // RespTime: DATETIME2(3) - 日期时间 ✓ 上传
        // Weight: VARCHAR(10) - 胶重（字符串） ✓ 上传
        // CmdID, ItemName, DevID, Status - 全部使用数据库默认值（不上传）
        let query = format!(
            "INSERT INTO [208_DEV2MES_DATA] (Data, Barcode, RespTime, Weight) \
             VALUES ('{}', '{}', '{}', '{}')",
            data.result,                        // Data: VARCHAR(10) - 直接转为字符串
            data.barcode.replace("'", "''"),    // Barcode: VARCHAR(50) - 转义单引号
            time_str,                           // RespTime: DATETIME2(3)
            data.heavy_glue                     // Weight: VARCHAR(10) - 直接转为字符串
        );

        sql.execute(&query).await?;
        Ok(())
    }

    /// 记录到SQLite日志
    pub fn log_to_sqlite(&self, db: &Database, plc_id: i32, data: &GluingDeviceData, success: bool) -> Result<()> {
        db.log_gluing_operation(&plc_id.to_string(), &data.barcode, data.heavy_glue, data.result, &data.time, success)
    }

    /// 处理完整的业务逻辑流程
    ///
    /// 1. 检查signal是否为True
    /// 2. 如果为True，读取PLC数据
    /// 3. 立即重置signal为False
    /// 4. 插入数据到SQL Server
    /// 5. 记录到SQLite
    pub async fn process(
        &self,
        plc_id: i32,
        plc: &PlcManager,
        sql: &mut SqlServerManager,
        db: &Database,
    ) -> Result<bool> {
        // 检查signal
        if !self.check_signal(plc)? {
            return Ok(false); // signal不为True，不需要处理
        }

        println!("[涂胶设备] 检测到signal为True，开始处理数据...");

        // 读取PLC数据
        let data = self.read_data_from_plc(plc)?;
        println!("[涂胶设备] 读取到数据: barcode={}, weight={}, result={}, time={}",
            data.barcode, data.heavy_glue, data.result, data.time);

        // 立即重置signal为False（在上传数据库之前）
        match self.reset_signal(plc) {
            Ok(_) => {
                println!("[涂胶设备] signal已重置为False");
            }
            Err(e) => {
                eprintln!("[涂胶设备] 重置signal失败: {}", e);
            }
        }

        let mut success = false;

        // 插入到SQL Server
        match self.insert_to_sqlserver(sql, &data).await {
            Ok(_) => {
                println!("[涂胶设备] 数据已成功插入到SQL Server");
                success = true;
            }
            Err(e) => {
                eprintln!("[涂胶设备] 插入SQL Server失败: {}", e);
            }
        }

        // 记录到SQLite日志
        match self.log_to_sqlite(db, plc_id, &data, success) {
            Ok(_) => {
                println!("[涂胶设备] 操作已记录到本地数据库");
            }
            Err(e) => {
                eprintln!("[涂胶设备] 记录到本地数据库失败: {}", e);
            }
        }

        Ok(true) // 返回True表示处理了数据
    }
}

/// 布线设备PLC数据结构
#[derive(Debug, Clone)]
pub struct WiringDeviceData {
    pub signal: bool,
    pub barcode: String,
    pub pokayoka_code: String,
    pub time: NaiveDateTime,
}

/// 布线设备地址配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WiringAddressConfig {
    pub db_number: i32,
    pub signal_byte: i32,
    pub signal_bit: u8,
    pub barcode_start: i32,
    pub barcode_max_len: usize,
    pub pokayoka_code_start: i32,
    pub pokayoka_code_max_len: usize,
    pub time_start: i32,
}

impl Default for WiringAddressConfig {
    fn default() -> Self {
        Self {
            db_number: 3,
            signal_byte: 12,
            signal_bit: 0,
            barcode_start: 18,
            barcode_max_len: 225,
            pokayoka_code_start: 243,  // 假设防错码地址
            pokayoka_code_max_len: 225,
            time_start: 0,
        }
    }
}

/// 布线设备业务逻辑处理器
#[derive(Clone)]
pub struct WiringDeviceHandler {
    plc1_config: WiringAddressConfig,  // PLC1配置（barcode发送设备）
    plc2_config: Option<WiringAddressConfig>,  // PLC2配置（可选，只接收PokayokaCode）
}

impl WiringDeviceHandler {
    /// 创建新的布线设备处理器
    pub fn new(plc1_config: WiringAddressConfig, plc2_config: Option<WiringAddressConfig>) -> Self {
        Self {
            plc1_config,
            plc2_config,
        }
    }

    /// 检查signal是否为True（只对PLC1有效）
    pub fn check_signal(&self, plc: &PlcManager) -> Result<bool> {
        let signal = plc.read_bool(
            self.plc1_config.db_number,
            self.plc1_config.signal_byte,
            self.plc1_config.signal_bit,
        )?;

        if signal {
            println!("[布线设备] 检测到signal=True (DB{}.DBX{}.{})",
                self.plc1_config.db_number,
                self.plc1_config.signal_byte,
                self.plc1_config.signal_bit
            );
        }

        Ok(signal)
    }

    /// 从PLC1读取barcode和时间
    pub fn read_barcode_from_plc(&self, plc: &PlcManager) -> Result<(String, NaiveDateTime)> {
        let db = self.plc1_config.db_number;

        // 读取barcode
        let barcode = plc.read_string(db, self.plc1_config.barcode_start, self.plc1_config.barcode_max_len)?;

        // 读取时间
        let time = plc.read_dtl(db, self.plc1_config.time_start)?;

        Ok((barcode, time))
    }

    /// 将PokayokaCode写入PLC1
    pub fn write_pokayoka_code_to_plc1(&self, plc: &PlcManager, pokayoka_code: &str) -> Result<()> {
        let db = self.plc1_config.db_number;
        plc.write_string(db, self.plc1_config.pokayoka_code_start, self.plc1_config.pokayoka_code_max_len, pokayoka_code)?;
        println!("[布线设备] 已写入PokayokaCode到PLC1: {}", pokayoka_code);
        Ok(())
    }

    /// 将PokayokaCode写入PLC2（如果配置了）
    pub fn write_pokayoka_code_to_plc2(&self, plc: &PlcManager, pokayoka_code: &str) -> Result<()> {
        if let Some(ref plc2_config) = self.plc2_config {
            let db = plc2_config.db_number;
            plc.write_string(db, plc2_config.pokayoka_code_start, plc2_config.pokayoka_code_max_len, pokayoka_code)?;
            println!("[布线设备] 已写入PokayokaCode到PLC2: {}", pokayoka_code);
            Ok(())
        } else {
            Ok(())  // 没有配置PLC2，跳过
        }
    }

    /// 重置signal为False
    pub fn reset_signal(&self, plc: &PlcManager) -> Result<()> {
        plc.write_bool(
            self.plc1_config.db_number,
            self.plc1_config.signal_byte,
            self.plc1_config.signal_bit,
            false,
        )
    }

    /// 插入barcode到SQL Server并获取PokayokaCode
    pub async fn insert_and_get_pokayoka_code(
        &self,
        sql: &mut SqlServerManager,
        barcode: &str,
        time: &NaiveDateTime,
    ) -> Result<String> {
        // 格式化时间为 DATETIME2(3)
        let time_str = time.format("%Y-%m-%d %H:%M:%S%.3f").to_string();

        // 插入数据到109_DEV2MES_DATA表
        let insert_query = format!(
            "INSERT INTO [109_DEV2MES_DATA] (Barcode, RespTime, PokayokaCode) \
             OUTPUT INSERTED.ID \
             VALUES ('{}', '{}', '')",
            barcode.replace("'", "''"),
            time_str
        );

        // 执行插入并获取ID
        let rows = sql.query(&insert_query).await?;

        if rows.is_empty() {
            return Err(anyhow::anyhow!("插入失败，未返回ID"));
        }

        // 获取插入的行ID
        let id: i64 = rows[0].get(0).ok_or_else(|| anyhow::anyhow!("无法获取ID"))?;

        // 等待SQL Server填充PokayokaCode（轮询查询）
        // TODO: 这里需要修改逻辑，而不是循环10次
        for attempt in 0..10 {
            tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;

            let query = format!(
                "SELECT PokayokaCode FROM [109_DEV2MES_DATA] WHERE ID = {}",
                id
            );

            let rows = sql.query(&query).await?;

            if let Some(row) = rows.first() {
                let pokayoka_code: &str = row.get(0).unwrap_or("");

                if !pokayoka_code.is_empty() {
                    println!("[布线设备] 从SQL Server获取到PokayokaCode: {}", pokayoka_code);
                    return Ok(pokayoka_code.to_string());
                }
            }

            println!("[布线设备] 等待SQL Server填充PokayokaCode... (尝试 {}/10)", attempt + 1);
        }

        Err(anyhow::anyhow!("超时：未能从SQL Server获取PokayokaCode"))
    }

    /// 记录到SQLite日志
    pub fn log_to_sqlite(
        &self,
        db: &Database,
        plc_id: i32,
        barcode: &str,
        pokayoka_code: &str,
        operation_time: &NaiveDateTime,
        success: bool
    ) -> Result<()> {
        db.log_wiring_operation(
            &plc_id.to_string(),
            barcode,
            pokayoka_code,
            operation_time,
            success
        )
    }
}
