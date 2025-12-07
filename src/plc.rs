use anyhow::Result;
use chrono::{Datelike, NaiveDateTime, Timelike, Weekday};
use encoding_rs::GBK;
use rust_snap7::S7Client;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// 值变化回调函数类型
pub type OnChangeCallback<T> = Box<dyn Fn(T, T) + Send + 'static>;

/// PLC连接配置
#[derive(Debug, Clone)]
pub struct PlcConfig {
    pub ip: String,
    pub rack: i32,
    pub slot: i32,
}

impl PlcConfig {
    pub fn new(ip: impl Into<String>, rack: i32, slot: i32) -> Self {
        Self {
            ip: ip.into(),
            rack,
            slot,
        }
    }
}

/// PLC连接管理器
#[derive(Clone)]
pub struct PlcManager {
    client: Arc<Mutex<S7Client>>,
    config: PlcConfig,
}

#[allow(dead_code)]
impl PlcManager {
    /// 创建新的PLC管理器
    pub fn new(config: PlcConfig) -> Result<Self> {
        let client = S7Client::create();
        Ok(Self {
            client: Arc::new(Mutex::new(client)),
            config,
        })
    }

    /// 连接到PLC
    pub fn connect(&self) -> Result<()> {
        let client = self.client.lock().unwrap();

        client
            .connect_to(&self.config.ip, self.config.rack, self.config.slot)
            .map_err(|e| anyhow::anyhow!(
                "连接PLC失败: {}:{}:{}, 错误: {:?}",
                self.config.ip, self.config.rack, self.config.slot, e
            ))?;

        println!(
            "成功连接到PLC: {}:{}:{}",
            self.config.ip, self.config.rack, self.config.slot
        );
        Ok(())
    }

    /// 断开与PLC的连接
    pub fn disconnect(&self) -> Result<()> {
        let client = self.client.lock().unwrap();
        client
            .disconnect()
            .map_err(|e| anyhow::anyhow!("断开PLC连接失败: {:?}", e))?;

        println!("已断开PLC连接");
        Ok(())
    }

    /// 检查是否已连接
    pub fn is_connected(&self) -> bool {
        let client = self.client.lock().unwrap();
        let mut connected = 0i32;
        if client.get_connected(&mut connected).is_ok() {
            connected != 0
        } else {
            false
        }
    }

    /// 从DB块读取数据
    ///
    /// # 参数
    /// * `db_number` - DB块编号
    /// * `start` - 起始地址
    /// * `size` - 读取字节数
    pub fn read_db(&self, db_number: i32, start: i32, size: i32) -> Result<Vec<u8>> {
        let mut buffer = vec![0u8; size as usize];
        let client = self.client.lock().unwrap();

        client
            .db_read(db_number, start, size, &mut buffer)
            .map_err(|e| anyhow::anyhow!(
                "从DB{}读取数据失败 (起始:{}, 大小:{}), 错误: {:?}",
                db_number, start, size, e
            ))?;

        Ok(buffer)
    }

    /// 写入数据到DB块
    ///
    /// # 参数
    /// * `db_number` - DB块编号
    /// * `start` - 起始地址
    /// * `data` - 要写入的数据
    pub fn write_db(&self, db_number: i32, start: i32, data: &[u8]) -> Result<()> {
        let client = self.client.lock().unwrap();
        let mut write_buffer = data.to_vec();

        client
            .db_write(db_number, start, data.len() as i32, &mut write_buffer)
            .map_err(|e| anyhow::anyhow!(
                "写入数据到DB{}失败 (起始:{}, 大小:{}), 错误: {:?}",
                db_number, start, data.len(), e
            ))?;

        Ok(())
    }

    /// 读取Bool值 (位)
    ///
    /// # 参数
    /// * `db_number` - DB块编号
    /// * `byte_offset` - 字节偏移
    /// * `bit_offset` - 位偏移 (0-7)
    pub fn read_bool(&self, db_number: i32, byte_offset: i32, bit_offset: u8) -> Result<bool> {
        let data = self.read_db(db_number, byte_offset, 1)?;
        let value = (data[0] & (1 << bit_offset)) != 0;
        Ok(value)
    }

    /// 写入Bool值 (位)
    ///
    /// # 参数
    /// * `db_number` - DB块编号
    /// * `byte_offset` - 字节偏移
    /// * `bit_offset` - 位偏移 (0-7)
    /// * `value` - 要写入的布尔值
    pub fn write_bool(
        &self,
        db_number: i32,
        byte_offset: i32,
        bit_offset: u8,
        value: bool,
    ) -> Result<()> {
        let mut data = self.read_db(db_number, byte_offset, 1)?;
        if value {
            data[0] |= 1 << bit_offset;
        } else {
            data[0] &= !(1 << bit_offset);
        }
        self.write_db(db_number, byte_offset, &data)
    }

    /// 读取Word值 (2字节无符号整数)
    pub fn read_word(&self, db_number: i32, start: i32) -> Result<u16> {
        let data = self.read_db(db_number, start, 2)?;
        Ok(u16::from_be_bytes([data[0], data[1]]))
    }

    /// 写入Word值 (2字节无符号整数)
    pub fn write_word(&self, db_number: i32, start: i32, value: u16) -> Result<()> {
        let data = value.to_be_bytes();
        self.write_db(db_number, start, &data)
    }

    /// 读取Int值 (2字节有符号整数)
    pub fn read_int(&self, db_number: i32, start: i32) -> Result<i16> {
        let data = self.read_db(db_number, start, 2)?;
        Ok(i16::from_be_bytes([data[0], data[1]]))
    }

    /// 写入Int值 (2字节有符号整数)
    pub fn write_int(&self, db_number: i32, start: i32, value: i16) -> Result<()> {
        let data = value.to_be_bytes();
        self.write_db(db_number, start, &data)
    }

    /// 读取DWord值 (4字节无符号整数)
    pub fn read_dword(&self, db_number: i32, start: i32) -> Result<u32> {
        let data = self.read_db(db_number, start, 4)?;
        Ok(u32::from_be_bytes([data[0], data[1], data[2], data[3]]))
    }

    /// 写入DWord值 (4字节无符号整数)
    pub fn write_dword(&self, db_number: i32, start: i32, value: u32) -> Result<()> {
        let data = value.to_be_bytes();
        self.write_db(db_number, start, &data)
    }

    /// 读取DInt值 (4字节有符号整数)
    pub fn read_dint(&self, db_number: i32, start: i32) -> Result<i32> {
        let data = self.read_db(db_number, start, 4)?;
        Ok(i32::from_be_bytes([data[0], data[1], data[2], data[3]]))
    }

    /// 写入DInt值 (4字节有符号整数)
    pub fn write_dint(&self, db_number: i32, start: i32, value: i32) -> Result<()> {
        let data = value.to_be_bytes();
        self.write_db(db_number, start, &data)
    }

    /// 读取Real值 (4字节浮点数)
    pub fn read_real(&self, db_number: i32, start: i32) -> Result<f32> {
        let data = self.read_db(db_number, start, 4)?;
        Ok(f32::from_be_bytes([data[0], data[1], data[2], data[3]]))
    }

    /// 写入Real值 (4字节浮点数)
    pub fn write_real(&self, db_number: i32, start: i32, value: f32) -> Result<()> {
        let data = value.to_be_bytes();
        self.write_db(db_number, start, &data)
    }

    /// 读取字符串 (String类型 - GBK编码，用于中文)
    ///
    /// # 参数
    /// * `db_number` - DB块编号
    /// * `start` - 起始地址
    /// * `max_length` - 字符串最大长度
    pub fn read_string_gbk(&self, db_number: i32, start: i32, max_length: usize) -> Result<String> {
        let data = self.read_db(db_number, start, (max_length + 2) as i32)?;
        let actual_length = data[1] as usize;
        let string_bytes = &data[2..2 + actual_length.min(max_length)];

        // 使用GBK解码
        let (decoded, _encoding, had_errors) = GBK.decode(string_bytes);
        if had_errors {
            return Err(anyhow::anyhow!("GBK解码时发现错误"));
        }
        Ok(decoded.to_string())
    }

    /// 读取字符串 (String类型 - ASCII/ISO-8859-1)
    ///
    /// # 参数
    /// * `db_number` - DB块编号
    /// * `start` - 起始地址
    /// * `max_length` - 字符串最大长度
    pub fn read_string(&self, db_number: i32, start: i32, max_length: usize) -> Result<String> {
        let data = self.read_db(db_number, start, (max_length + 2) as i32)?;
        let actual_length = data[1] as usize;
        let string_bytes = &data[2..2 + actual_length.min(max_length)];
        Ok(String::from_utf8_lossy(string_bytes).to_string())
    }

    /// 读取宽字符串 (WString类型 - UTF-16 Big Endian)
    ///
    /// # 参数
    /// * `db_number` - DB块编号
    /// * `start` - 起始地址
    /// * `max_length` - 字符串最大字符数
    pub fn read_wstring(&self, db_number: i32, start: i32, max_length: usize) -> Result<String> {
        // WString格式: [2字节最大长度] [2字节当前长度] [字符数据(UTF-16 BE)]
        let data = self.read_db(db_number, start, (max_length * 2 + 4) as i32)?;
        let actual_length = u16::from_be_bytes([data[2], data[3]]) as usize;
        let char_count = actual_length.min(max_length);

        // 读取UTF-16 BE字符数据
        let mut u16_chars = Vec::new();
        for i in 0..char_count {
            let offset = 4 + i * 2;
            if offset + 1 < data.len() {
                let char_code = u16::from_be_bytes([data[offset], data[offset + 1]]);
                u16_chars.push(char_code);
            }
        }

        String::from_utf16(&u16_chars)
            .map_err(|e| anyhow::anyhow!("UTF-16解码失败: {}", e))
    }

    /// 写入字符串 (String类型 - GBK编码，用于中文)
    ///
    /// # 参数
    /// * `db_number` - DB块编号
    /// * `start` - 起始地址
    /// * `max_length` - 字符串最大字节长度
    /// * `value` - 要写入的字符串
    pub fn write_string_gbk(
        &self,
        db_number: i32,
        start: i32,
        max_length: usize,
        value: &str,
    ) -> Result<()> {
        // 转换为GBK编码
        let (encoded, _encoding, had_errors) = GBK.encode(value);
        if had_errors {
            return Err(anyhow::anyhow!("GBK编码时发现错误"));
        }

        let bytes = encoded.as_ref();
        let actual_length = bytes.len().min(max_length);

        let mut data = vec![0u8; max_length + 2];
        data[0] = max_length as u8;
        data[1] = actual_length as u8;
        data[2..2 + actual_length].copy_from_slice(&bytes[..actual_length]);

        self.write_db(db_number, start, &data)
    }

    /// 写入字符串 (String类型 - ASCII)
    ///
    /// # 参数
    /// * `db_number` - DB块编号
    /// * `start` - 起始地址
    /// * `max_length` - 字符串最大长度
    /// * `value` - 要写入的字符串
    pub fn write_string(
        &self,
        db_number: i32,
        start: i32,
        max_length: usize,
        value: &str,
    ) -> Result<()> {
        let bytes = value.as_bytes();
        let actual_length = bytes.len().min(max_length);

        let mut data = vec![0u8; max_length + 2];
        data[0] = max_length as u8;
        data[1] = actual_length as u8;
        data[2..2 + actual_length].copy_from_slice(&bytes[..actual_length]);

        self.write_db(db_number, start, &data)
    }

    /// 写入宽字符串 (WString类型 - UTF-16 Big Endian)
    ///
    /// # 参数
    /// * `db_number` - DB块编号
    /// * `start` - 起始地址
    /// * `max_length` - 字符串最大字符数
    /// * `value` - 要写入的字符串
    pub fn write_wstring(
        &self,
        db_number: i32,
        start: i32,
        max_length: usize,
        value: &str,
    ) -> Result<()> {
        // 转换为UTF-16编码
        let u16_chars: Vec<u16> = value.encode_utf16().collect();
        let actual_length = u16_chars.len().min(max_length);

        // WString格式: [2字节最大长度] [2字节当前长度] [字符数据]
        let mut data = vec![0u8; max_length * 2 + 4];

        // 写入最大长度
        let max_len_bytes = (max_length as u16).to_be_bytes();
        data[0] = max_len_bytes[0];
        data[1] = max_len_bytes[1];

        // 写入当前长度
        let cur_len_bytes = (actual_length as u16).to_be_bytes();
        data[2] = cur_len_bytes[0];
        data[3] = cur_len_bytes[1];

        // 写入字符数据 (UTF-16 BE)
        for (i, &char_code) in u16_chars.iter().take(actual_length).enumerate() {
            let bytes = char_code.to_be_bytes();
            data[4 + i * 2] = bytes[0];
            data[4 + i * 2 + 1] = bytes[1];
        }

        self.write_db(db_number, start, &data)
    }

    /// 读取DTL值 (Date and Time Long - 12字节日期时间)
    ///
    /// # 参数
    /// * `db_number` - DB块编号
    /// * `start` - 起始地址
    ///
    /// # 返回
    /// 返回NaiveDateTime对象
    pub fn read_dtl(&self, db_number: i32, start: i32) -> Result<NaiveDateTime> {
        let data = self.read_db(db_number, start, 12)?;

        // 解析DTL结构
        let year = u16::from_be_bytes([data[0], data[1]]) as i32;
        let month = data[2] as u32;
        let day = data[3] as u32;
        // data[4] 是星期几，我们不需要（chrono会自动计算）
        let hour = data[5] as u32;
        let minute = data[6] as u32;
        let second = data[7] as u32;
        let nanosecond = u32::from_be_bytes([data[8], data[9], data[10], data[11]]);

        // 创建NaiveDateTime
        let date = chrono::NaiveDate::from_ymd_opt(year, month, day)
            .ok_or_else(|| anyhow::anyhow!("无效的日期: {}-{}-{}", year, month, day))?;

        let time = chrono::NaiveTime::from_hms_nano_opt(hour, minute, second, nanosecond)
            .ok_or_else(|| anyhow::anyhow!("无效的时间: {}:{}:{}.{}", hour, minute, second, nanosecond))?;

        Ok(NaiveDateTime::new(date, time))
    }

    /// 写入DTL值 (Date and Time Long - 12字节日期时间)
    ///
    /// # 参数
    /// * `db_number` - DB块编号
    /// * `start` - 起始地址
    /// * `datetime` - 要写入的日期时间
    pub fn write_dtl(&self, db_number: i32, start: i32, datetime: &NaiveDateTime) -> Result<()> {
        let mut data = vec![0u8; 12];

        // Year (2 bytes, big endian)
        let year_bytes = (datetime.year() as u16).to_be_bytes();
        data[0] = year_bytes[0];
        data[1] = year_bytes[1];

        // Month (1 byte, 1-12)
        data[2] = datetime.month() as u8;

        // Day (1 byte, 1-31)
        data[3] = datetime.day() as u8;

        // Weekday (1 byte, 1=Sunday, 7=Saturday)
        let weekday = match datetime.weekday() {
            Weekday::Sun => 1,
            Weekday::Mon => 2,
            Weekday::Tue => 3,
            Weekday::Wed => 4,
            Weekday::Thu => 5,
            Weekday::Fri => 6,
            Weekday::Sat => 7,
        };
        data[4] = weekday;

        // Hour (1 byte, 0-23)
        data[5] = datetime.hour() as u8;

        // Minute (1 byte, 0-59)
        data[6] = datetime.minute() as u8;

        // Second (1 byte, 0-59)
        data[7] = datetime.second() as u8;

        // Nanosecond (4 bytes, big endian)
        let nano_bytes = datetime.nanosecond().to_be_bytes();
        data[8] = nano_bytes[0];
        data[9] = nano_bytes[1];
        data[10] = nano_bytes[2];
        data[11] = nano_bytes[3];

        self.write_db(db_number, start, &data)
    }

    /// 获取最后一次错误的描述
    pub fn get_last_error(&self) -> String {
        let client = self.client.lock().unwrap();
        let mut error_code = 0i32;
        if client.get_last_error(&mut error_code).is_ok() {
            format!("错误代码: {}", error_code)
        } else {
            "无法获取错误信息".to_string()
        }
    }

    /// 监控Word值的变化
    ///
    /// # 参数
    /// * `db_number` - DB块编号
    /// * `start` - 起始地址
    /// * `interval` - 轮询间隔（毫秒）
    /// * `duration` - 监控持续时间（秒），None表示无限期
    /// * `on_change` - 值变化时的回调函数 (旧值, 新值)
    pub fn subscribe_word<F>(
        &self,
        db_number: i32,
        start: i32,
        interval_ms: u64,
        duration_secs: Option<u64>,
        mut on_change: F,
    ) -> Result<()>
    where
        F: FnMut(u16, u16),
    {
        let start_time = std::time::Instant::now();
        let mut last_value: Option<u16> = None;

        loop {
            // 检查是否超时
            if let Some(duration) = duration_secs {
                if start_time.elapsed().as_secs() >= duration {
                    break;
                }
            }

            // 读取当前值
            match self.read_word(db_number, start) {
                Ok(current_value) => {
                    if let Some(last) = last_value {
                        if current_value != last {
                            on_change(last, current_value);
                        }
                    }
                    last_value = Some(current_value);
                }
                Err(e) => {
                    eprintln!("订阅读取失败: {}", e);
                }
            }

            // 等待下次轮询
            std::thread::sleep(Duration::from_millis(interval_ms));
        }

        Ok(())
    }

    /// 监控Bool值的变化
    pub fn subscribe_bool<F>(
        &self,
        db_number: i32,
        byte_offset: i32,
        bit_offset: u8,
        interval_ms: u64,
        duration_secs: Option<u64>,
        mut on_change: F,
    ) -> Result<()>
    where
        F: FnMut(bool, bool),
    {
        let start_time = std::time::Instant::now();
        let mut last_value: Option<bool> = None;

        loop {
            if let Some(duration) = duration_secs {
                if start_time.elapsed().as_secs() >= duration {
                    break;
                }
            }

            match self.read_bool(db_number, byte_offset, bit_offset) {
                Ok(current_value) => {
                    if let Some(last) = last_value {
                        if current_value != last {
                            on_change(last, current_value);
                        }
                    }
                    last_value = Some(current_value);
                }
                Err(e) => {
                    eprintln!("订阅读取失败: {}", e);
                }
            }

            std::thread::sleep(Duration::from_millis(interval_ms));
        }

        Ok(())
    }

    /// 监控Real值的变化（浮点数比较使用epsilon）
    pub fn subscribe_real<F>(
        &self,
        db_number: i32,
        start: i32,
        interval_ms: u64,
        duration_secs: Option<u64>,
        epsilon: f32,
        mut on_change: F,
    ) -> Result<()>
    where
        F: FnMut(f32, f32),
    {
        let start_time = std::time::Instant::now();
        let mut last_value: Option<f32> = None;

        loop {
            if let Some(duration) = duration_secs {
                if start_time.elapsed().as_secs() >= duration {
                    break;
                }
            }

            match self.read_real(db_number, start) {
                Ok(current_value) => {
                    if let Some(last) = last_value {
                        if (current_value - last).abs() > epsilon {
                            on_change(last, current_value);
                        }
                    }
                    last_value = Some(current_value);
                }
                Err(e) => {
                    eprintln!("订阅读取失败: {}", e);
                }
            }

            std::thread::sleep(Duration::from_millis(interval_ms));
        }

        Ok(())
    }
}
