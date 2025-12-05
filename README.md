# 如皋MES项目 - PLC与SQL Server集成

基于Rust的工业数据采集与存储系统，用于西门子S7 PLC和SQL Server的数据集成。

## 功能特性

### PLC通讯
- 支持西门子S7-1200/1500系列PLC
- 完整的数据类型支持：Bool、Word、Int、DWord、DInt、Real、String、WString、DTL
- 支持GBK编码的中文字符串
- 数据订阅与监控
- 性能监测

### SQL Server功能
- 异步数据库操作
- 完整的CRUD支持
- 事务管理
- PLC数据自动存储
- 参数化查询

## 技术栈

- **语言**: Rust 2024版本
- **PLC**: rust-snap7 1.142.2
- **数据库**: tiberius 0.12
- **异步运行时**: tokio 1.0
- **编码**: encoding_rs 0.8
- **时间处理**: chrono 0.4

## 快速开始

### 系统要求

- Rust 1.70+
- SQL Server 2016+ (可选)
- 西门子S7-1200/1500 PLC (可选)

### 编译

```bash
git clone <仓库地址>
cd s7_SQLServer
cargo build --release
```

### 运行示例

```bash
cargo run
```

## 使用指南

### 1. PLC连接

```rust
use plc::{PlcConfig, PlcManager};

// 创建PLC配置
let config = PlcConfig::new("192.168.1.100", 0, 1);

// 连接
let plc = PlcManager::new(config)?;
plc.connect()?;
```

### 2. 读写PLC数据

#### Bool类型
```rust
plc.write_bool(3, 12, 0, true)?;
let value = plc.read_bool(3, 12, 0)?;
```

#### Word类型
```rust
plc.write_word(3, 276, 1234)?;
let word = plc.read_word(3, 276)?;
```

#### Real类型
```rust
plc.write_real(3, 14, 3.14159)?;
let real = plc.read_real(3, 14)?;
```

#### String (ASCII)
```rust
plc.write_string(3, 50, 20, "Hello PLC")?;
let str = plc.read_string(3, 50, 20)?;
```

#### String (GBK - 中文)
```rust
plc.write_string_gbk(3, 18, 254, "中文文本")?;
let chinese = plc.read_string_gbk(3, 18, 254)?;
```

#### DTL (日期时间)
```rust
use chrono::NaiveDateTime;

let now = chrono::Local::now().naive_local();
plc.write_dtl(3, 0, &now)?;

let datetime = plc.read_dtl(3, 0)?;
```

### 3. 数据订阅

```rust
use std::sync::{Arc, Mutex};

let count = Arc::new(Mutex::new(0));
let count_clone = count.clone();

plc.subscribe_word(
    3, 276,      // DB3.DBW276
    100,         // 轮询间隔（毫秒）
    Some(10),    // 持续时间（秒）
    move |old, new| {
        println!("值变化: {} -> {}", old, new);
    },
)?;
```

### 4. SQL Server操作

```rust
use sqlserver::{SqlServerConfig, SqlServerManager};

// 连接到SQL Server
let config = SqlServerConfig::new(
    "localhost", 1433, "TestDB", "sa", "password"
);
let mut sql = SqlServerManager::new(config);
sql.connect().await?;

// 创建表
sql.execute("
    CREATE TABLE PLCData (
        Id INT PRIMARY KEY IDENTITY(1,1),
        TagName NVARCHAR(100),
        Value FLOAT,
        Timestamp DATETIME2 DEFAULT GETDATE()
    )
").await?;

// 插入数据
sql.execute("
    INSERT INTO PLCData (TagName, Value)
    VALUES ('Temperature', 25.5)
").await?;

// 查询数据
let rows = sql.query("SELECT * FROM PLCData").await?;
for row in rows {
    let tag: &str = row.get("TagName").unwrap_or("");
    let val: f64 = row.get("Value").unwrap_or(0.0);
    println!("标签: {}, 值: {}", tag, val);
}
```

### 5. PLC到数据库集成

```rust
// 连接PLC
let plc = PlcManager::new(PlcConfig::new("192.168.1.100", 0, 1))?;
plc.connect()?;

// 连接SQL Server
let mut sql = SqlServerManager::new(sql_config);
sql.connect().await?;

// 从PLC读取数据并存储到数据库
let value = plc.read_word(3, 276)?;
let sql_cmd = format!(
    "INSERT INTO PLCData (TagName, Value) VALUES ('DB3.DBW276', {})",
    value
);
sql.execute(&sql_cmd).await?;
```

## 性能指标

基于实际测试（网络延迟约10-30ms）：

| 操作 | 数据类型 | 读取时间 | 写入时间 |
|------|---------|---------|---------|
| Bool | 1字节 | 17.85ms | 49.14ms |
| Word | 2字节 | 11.37ms | 12.60ms |
| Real | 4字节 | 10.77ms | 9.47ms |
| String (GBK) | 254字节 | 21.09ms | 23.53ms |
| DTL | 12字节 | 31.47ms | 28.88ms |

**建议:**
- 轮询间隔 >= 50ms
- 批量读取使用 `read_db()`
- 高频操作优先使用较小的数据类型

## 项目结构

```
s7_SQLServer/
├── src/
│   ├── main.rs          # 主程序及示例
│   ├── plc.rs           # PLC通讯模块
│   └── sqlserver.rs     # SQL Server模块
├── Cargo.toml           # 依赖配置
├── README.md            # 本文件
└── CLAUDE.md            # 项目说明
```


## 更新日志

### v0.1.0 (2025-12-05)
- 基础PLC通讯功能
- 完整数据类型支持
- SQL Server集成
- 数据订阅功能
- 性能监测
- 中文字符串支持（GBK编码）
