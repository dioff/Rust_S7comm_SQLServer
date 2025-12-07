use anyhow::Result;
use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::plc::PlcManager;
use crate::sqlserver::SqlServerManager;
use crate::database::{Database, PlcDataType, PlcTagTemplate, PlcTagConfig};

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
    /// 获取业务类型的TAG模板
    pub fn get_tag_templates(&self, is_barcode_sender: bool) -> Vec<PlcTagTemplate> {
        match self {
            BusinessType::Gluing => vec![
                PlcTagTemplate {
                    tag_name: "Signal".to_string(),
                    data_type: PlcDataType::Bool,
                    default_db: 3,
                    default_start: 12,
                    default_bit_offset: Some(0),
                    default_max_length: None,
                    is_required: true,
                    description: "触发信号，True时上传数据".to_string(),
                },
                PlcTagTemplate {
                    tag_name: "Barcode".to_string(),
                    data_type: PlcDataType::String,
                    default_db: 3,
                    default_start: 18,
                    default_bit_offset: None,
                    default_max_length: Some(225),
                    is_required: true,
                    description: "产品条码".to_string(),
                },
                PlcTagTemplate {
                    tag_name: "HeavyGlue".to_string(),
                    data_type: PlcDataType::Real,
                    default_db: 3,
                    default_start: 14,
                    default_bit_offset: None,
                    default_max_length: None,
                    is_required: true,
                    description: "胶重 (Real浮点数)".to_string(),
                },
                PlcTagTemplate {
                    tag_name: "Result".to_string(),
                    data_type: PlcDataType::Int,
                    default_db: 3,
                    default_start: 280,
                    default_bit_offset: None,
                    default_max_length: None,
                    is_required: true,
                    description: "结果 (1=OK, 2=NG, 0=异常)".to_string(),
                },
                PlcTagTemplate {
                    tag_name: "Time".to_string(),
                    data_type: PlcDataType::DTL,
                    default_db: 3,
                    default_start: 0,
                    default_bit_offset: None,
                    default_max_length: None,
                    is_required: true,
                    description: "操作时间".to_string(),
                },
            ],
            BusinessType::Wiring => {
                if is_barcode_sender {
                    // PLC1: 发送barcode的设备
                    vec![
                        PlcTagTemplate {
                            tag_name: "Signal".to_string(),
                            data_type: PlcDataType::Bool,
                            default_db: 3,
                            default_start: 12,
                            default_bit_offset: Some(0),
                            default_max_length: None,
                            is_required: true,
                            description: "触发信号 (仅PLC1)".to_string(),
                        },
                        PlcTagTemplate {
                            tag_name: "Barcode".to_string(),
                            data_type: PlcDataType::String,
                            default_db: 3,
                            default_start: 18,
                            default_bit_offset: None,
                            default_max_length: Some(225),
                            is_required: true,
                            description: "产品条码 (仅PLC1)".to_string(),
                        },
                        PlcTagTemplate {
                            tag_name: "Time".to_string(),
                            data_type: PlcDataType::DTL,
                            default_db: 3,
                            default_start: 0,
                            default_bit_offset: None,
                            default_max_length: None,
                            is_required: true,
                            description: "操作时间 (仅PLC1)".to_string(),
                        },
                        PlcTagTemplate {
                            tag_name: "PokayokaCode".to_string(),
                            data_type: PlcDataType::String,
                            default_db: 3,
                            default_start: 243,
                            default_bit_offset: None,
                            default_max_length: Some(225),
                            is_required: true,
                            description: "防错码 (从SQL Server接收)".to_string(),
                        },
                    ]
                } else {
                    // PLC2: 仅接收PokayokaCode的设备
                    vec![
                        PlcTagTemplate {
                            tag_name: "PokayokaCode".to_string(),
                            data_type: PlcDataType::String,
                            default_db: 3,
                            default_start: 243,
                            default_bit_offset: None,
                            default_max_length: Some(225),
                            is_required: true,
                            description: "防错码 (从SQL Server接收)".to_string(),
                        },
                    ]
                }
            }
        }
    }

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
    tag_configs: HashMap<String, PlcTagConfig>,
}

impl GluingDeviceHandler {
    /// 创建新的涂胶设备处理器
    pub fn new(tag_configs: Vec<PlcTagConfig>) -> Self {
        let mut configs_map = HashMap::new();
        for tag in tag_configs {
            configs_map.insert(tag.tag_name.clone(), tag);
        }
        Self {
            tag_configs: configs_map,
        }
    }

    /// 获取TAG配置
    fn get_tag(&self, tag_name: &str) -> Result<&PlcTagConfig> {
        self.tag_configs.get(tag_name)
            .ok_or_else(|| anyhow::anyhow!("找不到TAG配置: {}", tag_name))
    }

    /// 从PLC读取涂胶设备数据
    pub fn read_data_from_plc(&self, plc: &PlcManager) -> Result<GluingDeviceData> {
        // 读取signal
        let signal_tag = self.get_tag("signal")?;
        let signal = match signal_tag.data_type {
            PlcDataType::Bool => plc.read_bool(
                signal_tag.db_number,
                signal_tag.start_address,
                signal_tag.bit_offset.unwrap_or(0)
            )?,
            _ => return Err(anyhow::anyhow!("Signal TAG必须配置为Bool类型"))
        };

        // 读取barcode
        let barcode_tag = self.get_tag("barcode")?;
        let barcode = match barcode_tag.data_type {
            PlcDataType::String => plc.read_string(
                barcode_tag.db_number,
                barcode_tag.start_address,
                barcode_tag.max_length.unwrap_or(255) as usize
            )?,
            PlcDataType::StringGBK => plc.read_string_gbk(
                barcode_tag.db_number,
                barcode_tag.start_address,
                barcode_tag.max_length.unwrap_or(255) as usize
            )?,
            _ => return Err(anyhow::anyhow!("Barcode TAG必须配置为String或StringGBK类型"))
        };

        // 读取heavyGlue
        let heavy_glue_tag = self.get_tag("heavyGlue")?;
        let heavy_glue = match heavy_glue_tag.data_type {
            PlcDataType::Real => plc.read_real(heavy_glue_tag.db_number, heavy_glue_tag.start_address)?,
            PlcDataType::DInt => plc.read_dint(heavy_glue_tag.db_number, heavy_glue_tag.start_address)? as f32,
            PlcDataType::Int => plc.read_int(heavy_glue_tag.db_number, heavy_glue_tag.start_address)? as f32,
            PlcDataType::Word => plc.read_word(heavy_glue_tag.db_number, heavy_glue_tag.start_address)? as f32,
            PlcDataType::DWord => plc.read_dword(heavy_glue_tag.db_number, heavy_glue_tag.start_address)? as f32,
            _ => return Err(anyhow::anyhow!("HeavyGlue TAG配置的数据类型 {:?} 不支持转换为浮点数", heavy_glue_tag.data_type))
        };

        // 读取Result
        let result_tag = self.get_tag("Result")?;
        let result = match result_tag.data_type {
            PlcDataType::Int => plc.read_int(result_tag.db_number, result_tag.start_address)? as i32,
            PlcDataType::DInt => plc.read_dint(result_tag.db_number, result_tag.start_address)?,
            PlcDataType::Word => plc.read_word(result_tag.db_number, result_tag.start_address)? as i32,
            PlcDataType::DWord => plc.read_dword(result_tag.db_number, result_tag.start_address)? as i32,
            _ => return Err(anyhow::anyhow!("Result TAG配置的数据类型 {:?} 不支持转换为整数", result_tag.data_type))
        };

        // 读取Time
        let time_tag = self.get_tag("Time")?;
        let time = match time_tag.data_type {
            PlcDataType::DTL => plc.read_dtl(time_tag.db_number, time_tag.start_address)?,
            _ => return Err(anyhow::anyhow!("Time TAG必须配置为DTL类型"))
        };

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
        let signal_tag = self.get_tag("signal")?;
        let signal = plc.read_bool(
            signal_tag.db_number,
            signal_tag.start_address,
            signal_tag.bit_offset.unwrap_or(0)
        )?;

        // 添加调试日志（只在signal为True时输出，避免日志过多）
        if signal {
            println!("[涂胶设备] 检测到signal=True (DB{}.DBX{}.{})",
                signal_tag.db_number,
                signal_tag.start_address,
                signal_tag.bit_offset.unwrap_or(0)
            );
        }

        Ok(signal)
    }

    /// 重置signal为False
    pub fn reset_signal(&self, plc: &PlcManager) -> Result<()> {
        let signal_tag = self.get_tag("signal")?;
        plc.write_bool(
            signal_tag.db_number,
            signal_tag.start_address,
            signal_tag.bit_offset.unwrap_or(0),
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
    plc1_tag_configs: HashMap<String, PlcTagConfig>,  // PLC1的TAG配置（barcode发送设备）
    associated_plc_tags: Vec<(i32, HashMap<String, PlcTagConfig>)>,  // 关联PLC的TAG配置列表：(PLC_ID, TAG配置)
    timeout_seconds: i32,  // 等待PokayokaCode的超时时间（秒）
}

impl WiringDeviceHandler {
    /// 创建新的布线设备处理器
    pub fn new(
        plc1_tags: Vec<PlcTagConfig>,
        associated_plc_tags: Vec<(i32, Vec<PlcTagConfig>)>,
        timeout_seconds: i32
    ) -> Self {
        // 转换PLC1 TAG配置为HashMap
        let mut plc1_configs_map = HashMap::new();
        for tag in plc1_tags {
            plc1_configs_map.insert(tag.tag_name.clone(), tag);
        }

        // 转换关联PLC的TAG配置为HashMap列表
        let associated_configs = associated_plc_tags
            .into_iter()
            .map(|(plc_id, tags)| {
                let mut map = HashMap::new();
                for tag in tags {
                    map.insert(tag.tag_name.clone(), tag);
                }
                (plc_id, map)
            })
            .collect();

        Self {
            plc1_tag_configs: plc1_configs_map,
            associated_plc_tags: associated_configs,
            timeout_seconds,
        }
    }

    /// 从PLC1获取TAG配置
    fn get_plc1_tag(&self, tag_name: &str) -> Result<&PlcTagConfig> {
        self.plc1_tag_configs.get(tag_name)
            .ok_or_else(|| anyhow::anyhow!("PLC1找不到TAG配置: {}", tag_name))
    }

    /// 从关联PLC获取TAG配置
    // fn get_associated_plc_tag(&self, plc_id: i32, tag_name: &str) -> Result<&PlcTagConfig> {
    //     self.associated_plc_tags
    //         .iter()
    //         .find(|(id, _)| *id == plc_id)
    //         .and_then(|(_, configs)| configs.get(tag_name))
    //         .ok_or_else(|| anyhow::anyhow!("PLC {} 找不到TAG配置: {}", plc_id, tag_name))
    // }

    /// 检查signal是否为True（只对PLC1有效）
    pub fn check_signal(&self, plc: &PlcManager) -> Result<bool> {
        let signal_tag = self.get_plc1_tag("signal")?;
        let signal = plc.read_bool(
            signal_tag.db_number,
            signal_tag.start_address,
            signal_tag.bit_offset.unwrap_or(0)
        )?;

        if signal {
            println!("[布线设备] 检测到signal=True (DB{}.DBX{}.{})",
                signal_tag.db_number,
                signal_tag.start_address,
                signal_tag.bit_offset.unwrap_or(0)
            );
        }

        Ok(signal)
    }

    /// 从PLC1读取barcode和时间
    pub fn read_barcode_from_plc(&self, plc: &PlcManager) -> Result<(String, NaiveDateTime)> {
        // 读取barcode
        let barcode_tag = self.get_plc1_tag("barcode")?;
        let barcode = match barcode_tag.data_type {
            PlcDataType::String => plc.read_string(
                barcode_tag.db_number,
                barcode_tag.start_address,
                barcode_tag.max_length.unwrap_or(255) as usize
            )?,
            PlcDataType::StringGBK => plc.read_string_gbk(
                barcode_tag.db_number,
                barcode_tag.start_address,
                barcode_tag.max_length.unwrap_or(255) as usize
            )?,
            _ => return Err(anyhow::anyhow!("Barcode TAG必须配置为String或StringGBK类型"))
        };

        // 读取时间
        let time_tag = self.get_plc1_tag("Time")?;
        let time = match time_tag.data_type {
            PlcDataType::DTL => plc.read_dtl(time_tag.db_number, time_tag.start_address)?,
            _ => return Err(anyhow::anyhow!("Time TAG必须配置为DTL类型"))
        };

        Ok((barcode, time))
    }

    /// 将PokayokaCode写入PLC1
    pub fn write_pokayoka_code_to_plc1(&self, plc: &PlcManager, pokayoka_code: &str) -> Result<()> {
        let pokayoka_tag = self.get_plc1_tag("PokayokaCode")?;
        match pokayoka_tag.data_type {
            PlcDataType::String => plc.write_string(
                pokayoka_tag.db_number,
                pokayoka_tag.start_address,
                pokayoka_tag.max_length.unwrap_or(255) as usize,
                pokayoka_code
            )?,
            PlcDataType::StringGBK => plc.write_string_gbk(
                pokayoka_tag.db_number,
                pokayoka_tag.start_address,
                pokayoka_tag.max_length.unwrap_or(255) as usize,
                pokayoka_code
            )?,
            _ => return Err(anyhow::anyhow!("PokayokaCode TAG必须配置为String或StringGBK类型"))
        };
        println!("[布线设备] 已写入PokayokaCode到PLC1: {}", pokayoka_code);
        Ok(())
    }

    /// 将PokayokaCode写入关联的PLC（根据PLC连接池）
    pub fn write_pokayoka_code_to_associated_plcs(
        &self,
        plc_connections: &std::collections::HashMap<i32, crate::app_state::PlcConnection>,
        pokayoka_code: &str
    ) -> Result<()> {
        for (plc_id, tag_configs) in &self.associated_plc_tags {
            // 检查PLC是否连接
            if let Some(plc_conn) = plc_connections.get(plc_id) {
                // 查找PokayokaCode TAG配置
                if let Some(pokayoka_tag) = tag_configs.get("PokayokaCode") {
                    let plc = &plc_conn.manager;

                    match pokayoka_tag.data_type {
                        PlcDataType::String => plc.write_string(
                            pokayoka_tag.db_number,
                            pokayoka_tag.start_address,
                            pokayoka_tag.max_length.unwrap_or(255) as usize,
                            pokayoka_code
                        )?,
                        PlcDataType::StringGBK => plc.write_string_gbk(
                            pokayoka_tag.db_number,
                            pokayoka_tag.start_address,
                            pokayoka_tag.max_length.unwrap_or(255) as usize,
                            pokayoka_code
                        )?,
                        _ => {
                            eprintln!("[布线设备] PLC {} 的PokayokaCode TAG类型不正确", plc_id);
                            continue;
                        }
                    };

                    println!("[布线设备] 已写入PokayokaCode到关联PLC {}: {}", plc_id, pokayoka_code);
                } else {
                    eprintln!("[布线设备] PLC {} 没有配置PokayokaCode TAG", plc_id);
                }
            } else {
                eprintln!("[布线设备] 关联PLC {} 未连接，跳过写入", plc_id);
            }
        }
        Ok(())
    }

    /// 重置signal为False
    pub fn reset_signal(&self, plc: &PlcManager) -> Result<()> {
        let signal_tag = self.get_plc1_tag("signal")?;
        plc.write_bool(
            signal_tag.db_number,
            signal_tag.start_address,
            signal_tag.bit_offset.unwrap_or(0),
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

        println!("[布线设备] 已插入barcode到SQL Server，等待MES系统填充PokayokaCode (超时: {}秒)...", self.timeout_seconds);

        // 等待SQL Server填充PokayokaCode（基于时间的轮询）
        let start_time = std::time::Instant::now();
        let timeout_duration = std::time::Duration::from_secs(self.timeout_seconds as u64);
        let mut attempt = 0;

        loop {
            // 检查是否超时
            if start_time.elapsed() >= timeout_duration {
                return Err(anyhow::anyhow!(
                    "超时：等待{}秒后仍未能从SQL Server获取PokayokaCode",
                    self.timeout_seconds
                ));
            }

            // 等待500ms再查询
            tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
            attempt += 1;

            let query = format!(
                "SELECT PokayokaCode FROM [109_DEV2MES_DATA] WHERE ID = {}",
                id
            );

            let rows = sql.query(&query).await?;

            if let Some(row) = rows.first() {
                let pokayoka_code: &str = row.get(0).unwrap_or("");

                if !pokayoka_code.is_empty() {
                    println!("[布线设备] 从SQL Server获取到PokayokaCode: {} (耗时: {:.1}秒, 尝试次数: {})",
                        pokayoka_code,
                        start_time.elapsed().as_secs_f64(),
                        attempt
                    );
                    return Ok(pokayoka_code.to_string());
                }
            }

            // 每隔5秒输出一次等待信息
            if attempt % 10 == 0 {
                println!("[布线设备] 等待SQL Server填充PokayokaCode... (已等待: {:.1}秒)",
                    start_time.elapsed().as_secs_f64()
                );
            }
        }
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
