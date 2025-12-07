# 如皋MES中间表通讯插件

[![Tauri](https://img.shields.io/badge/Tauri-2.1-blue.svg)](https://tauri.app/)
[![Rust](https://img.shields.io/badge/Rust-1.70+-orange.svg)](https://www.rust-lang.org/)

基于 Tauri 2 开发的跨平台桌面应用程序，用于实现西门子 S7 PLC 与 SQL Server 数据库之间的数据采集与交互。支持涂胶设备和布线设备的数据采集业务流程。

## 目录

- [功能特性](#功能特性)
- [技术架构](#技术架构)
- [系统要求](#系统要求)
- [快速开始](#快速开始)
- [业务场景](#业务场景)
- [使用指南](#使用指南)
- [项目结构](#项目结构)
- [开发指南](#开发指南)
- [性能指标](#性能指标)
- [更新日志](#更新日志)

---

## 功能特性

### 核心功能
- **用户管理系统**
  - 基于角色的权限控制（管理员/普通用户）
  - 密码加密存储（bcrypt）
  - 用户登录验证和会话管理
  - TAG标签配置管理

- **PLC通讯管理**
  - 支持西门子 S7-1200/1500 系列 PLC
  - 多PLC配置与并发连接
  - 实时数据读取与写入
  - 完整数据类型支持（Bool、Word、Int、Real、String、DTL等）
  - GBK编码中文字符串支持
  - 连接状态实时监控

- **SQL Server集成**
  - 异步数据库操作
  - 多数据库配置管理
  - 事务管理与参数化查询
  - 自动数据上传与回填
  - 连接池管理

- **业务流程支持**
  - **涂胶设备业务**：采集胶重、条码、结果数据并上传
  - **布线设备业务**：双PLC协同，防错码自动分发
  - 本地SQLite日志记录
  - 数据监控与查询检索
  - 分页显示与多条件过滤

- **用户界面**
  - 现代化的Web界面
  - 实时连接状态指示灯
  - 系统托盘支持
  - 数据监控仪表板
  - 可视化配置管理

---

## 技术架构

### 后端技术栈
| 技术 | 版本 | 用途 |
|------|------|------|
| [Rust](https://www.rust-lang.org/) | 1.70+ | 核心编程语言 |
| [Tauri](https://tauri.app/) | 2.1 | 跨平台桌面应用框架 |
| [rust-snap7](https://crates.io/crates/rust-snap7) | 1.142.2 | S7协议通信库 |
| [tiberius](https://crates.io/crates/tiberius) | 0.12 | SQL Server连接驱动 |
| [rusqlite](https://crates.io/crates/rusqlite) | 0.32 | SQLite本地数据库 |
| [tokio](https://tokio.rs/) | 1.0 | 异步运行时 |
| [bcrypt](https://crates.io/crates/bcrypt) | 0.15 | 密码加密 |
| [serde](https://serde.rs/) | 1.0 | 序列化/反序列化 |

### 前端技术栈
- HTML5 + CSS3
- Vanilla JavaScript
- Tauri IPC 通信

### 数据库
- **SQLite**：本地配置存储（用户、PLC配置、SQL Server配置、TAG标签）
- **SQL Server**：生产数据存储（208_DEV2MES_DATA、109_DEV2MES_DATA）

---

## 系统要求

### Windows
- Windows 10/11 (64-bit)
- WebView2 Runtime（通常已预装）
- .NET Framework 4.5+（用于SQL Server连接）

### Linux
```bash
# Ubuntu/Debian
sudo apt update
sudo apt install libwebkit2gtk-4.1-dev \
  build-essential \
  curl \
  wget \
  file \
  libxdo-dev \
  libssl-dev \
  libayatana-appindicator3-dev \
  librsvg2-dev
```

### macOS
- macOS 10.15+
- 系统依赖通常已预装

### 网络要求
- PLC网络可达（推荐局域网）
- SQL Server网络可达
- 网络延迟 < 100ms（推荐）

---

## 快速开始

### 1. 安装依赖

#### 安装 Rust
```bash
# Windows/macOS/Linux
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

#### 安装系统依赖（仅Linux）
参见[系统要求](#系统要求)章节

### 2. 克隆项目
```bash
git clone <repository-url>
cd s7_SQLServer
```

### 3. 开发模式运行
```bash
# 启动开发服务器（热重载）
cargo tauri dev
```

### 4. 构建发布版本
```bash
# 构建生产版本
cargo tauri build

# 输出位置：
# Windows: target/release/bundle/msi/
# Linux: target/release/bundle/deb/ 或 appimage/
# macOS: target/release/bundle/dmg/
```

### 5. 首次使用
1. 启动应用程序
2. 使用默认账号登录：
   - 用户名：`admin`
   - 密码：`admin123`
3. 进入配置页面添加PLC和SQL Server配置
4. 返回主页建立连接
5. 在数据监控页面查看实时数据

---

## 业务场景

### 业务一：涂胶设备数据采集

**PLC字段配置**
```
DB块结构：
├── signal (Bool)       - 数据就绪信号
├── barcode (String)    - 产品条码
├── heavyGlue (Real)    - 胶重值
├── Result (Int)        - 检测结果（1=OK, 2=NG, 0=异常）
└── Time (DTL)          - 采集时间
```

**数据流程**
1. PLC将 `signal` 置为 `True`
2. 系统读取 PLC 数据
3. 数据写入 SQL Server 表 `208_DEV2MES_DATA`：
   - `Barcode` ← barcode
   - `Data` ← Result
   - `Weight` ← heavyGlue
   - `RespTime` ← Time
4. 操作记录存入本地 SQLite 日志
5. 系统将 `signal` 置回 `False`

**SQL Server表结构**
```sql
CREATE TABLE [dbo].[208_DEV2MES_DATA] (
    [ID]        BIGINT IDENTITY(1,1) PRIMARY KEY,
    [CmdID]     INT NULL,
    [ItemName]  NVARCHAR(100) NULL,
    [Data]      VARCHAR(10) NOT NULL,      -- PLC结果数据
    [DevID]     VARCHAR(50) NULL,
    [Barcode]   VARCHAR(50) NOT NULL,      -- 产品条码
    [RespTime]  DATETIME2(3) NOT NULL,     -- 响应时间
    [Weight]    VARCHAR(10) NOT NULL,      -- 胶重值
    [Status]    INT NULL                   -- 回填状态
);
```

---

### 业务二：布线设备双PLC协同

**PLC1字段配置（主PLC - 发送条码）**
```
DB块结构：
├── Time (DTL)          - 采集时间
├── signal (Bool)       - 数据就绪信号
├── PokayokaCode (String) - 防错码（待写入）
└── barcode (String)    - 产品条码
```

**PLC2字段配置（从PLC - 仅接收防错码）**
```
DB块结构：
└── PokayokaCode (String) - 防错码（待写入）
```

**数据流程**
1. PLC1 将 `signal` 置为 `True`
2. 系统从 PLC1 读取 `barcode`
3. 数据写入 SQL Server 表 `109_DEV2MES_DATA`
4. 系统查询 SQL Server 获取对应的 `PokayokaCode`
5. 系统将 `PokayokaCode` 写入 PLC1 和 PLC2
6. 写入完成后将 PLC1 的 `signal` 置为 `False`
7. 操作记录存入本地 SQLite 日志

**SQL Server表结构**
```sql
CREATE TABLE [dbo].[109_DEV2MES_DATA] (
    [ID]            BIGINT IDENTITY(1,1) PRIMARY KEY,
    [CmdID]         INT NULL,
    [ItemName]      NVARCHAR(100) NULL,
    [Data]          INT NULL,
    [DevID]         NVARCHAR(50) NULL,
    [Barcode]       VARCHAR(50) NOT NULL,      -- PLC条码
    [RespTime]      DATETIME2(3) NOT NULL,     -- 采集时间
    [Status]        INT NULL,
    [PartNo]        NVARCHAR(50) NULL,
    [PokayokaCode]  VARCHAR(50) NOT NULL       -- 防错代码
);
```

---

## 使用指南

### 用户管理

#### 登录
1. 启动应用
2. 输入用户名和密码
3. 点击"登录"

#### 修改密码
1. 进入"配置"页面
2. 切换到"修改密码"标签
3. 输入新密码并确认
4. 点击"修改密码"

#### 角色权限
- **管理员**：完整权限（配置管理、用户管理、TAG管理）
- **普通用户**：仅数据监控权限

---

### PLC配置

#### 添加PLC
1. 进入"配置" → "PLC配置"
2. 点击"添加PLC"
3. 填写配置信息：
   - **名称**：自定义名称（如"涂胶设备1"）
   - **IP地址**：PLC的IP地址（如 192.168.1.10）
   - **Rack**：通常为 0
   - **Slot**：S7-1200通常为1，S7-1500可能为2
   - **业务类型**：选择"涂胶"或"布线"
   - **是否发送条码**（仅布线业务）：标记PLC1为主PLC
4. 点击"测试连接"验证配置
5. 保存配置

#### 编辑/删除PLC
- 点击PLC列表中的"编辑"或"删除"按钮
- 断开连接后才能删除配置

---

### SQL Server配置

#### 添加数据库
1. 进入"配置" → "SQL Server配置"
2. 点击"添加数据库"
3. 填写配置信息：
   - **名称**：自定义名称
   - **服务器地址**：SQL Server IP/域名
   - **端口**：默认 1433
   - **数据库名**：目标数据库名
   - **用户名**：SQL Server登录用户
   - **密码**：SQL Server密码
4. 点击"测试连接"验证配置
5. 保存配置

#### 编辑/删除数据库
- 点击数据库列表中的"编辑"或"删除"按钮
- 断开连接后才能删除配置

---

### 连接管理

#### 建立连接
1. 在主页面查看PLC和数据库列表
2. 点击"连接"按钮
3. 状态灯变绿表示连接成功

#### 断开连接
1. 点击"断开"按钮
2. 状态灯变灰表示已断开

#### 状态指示
- 🟢 绿色：已连接
- 🔴 红色：连接失败
- ⚪ 灰色：未连接

---

### 数据监控

#### 查看实时数据
1. 切换到"数据监控"页面
2. 选择业务类型（涂胶/布线）
3. 查看数据表格

#### 数据检索
1. 点击"开启搜索"按钮
2. 设置过滤条件：
   - 时间范围
   - 条码
   - 胶重（仅涂胶）
   - 结果（仅涂胶）
   - 上传状态
3. 点击"搜索"

#### 分页导航
- 使用页面底部的分页控件
- 每页显示10-50条记录（可配置）

---

## 项目结构

```
s7_SQLServer/
│
├── src/                          # Rust后端源码
│   ├── main.rs                   # Tauri应用入口
│   ├── lib.rs                    # 库模块入口
│   ├── app_state.rs              # 全局应用状态管理
│   ├── commands.rs               # Tauri命令处理（前后端通信）
│   ├── database.rs               # SQLite本地数据库操作
│   ├── plc.rs                    # S7 PLC通信模块
│   ├── sqlserver.rs              # SQL Server连接模块
│   └── business_logic.rs         # 业务逻辑（涂胶/布线）
│
├── ui/                           # 前端界面
│   ├── index.html                # 主HTML页面
│   ├── styles.css                # 样式表
│   └── app.js                    # 前端逻辑（Tauri IPC调用）
│
├── icons/                        # 应用图标资源
│   └── icon.ico                  # Windows图标
│
├── target/                       # 构建输出目录（自动生成）
│   ├── debug/                    # 调试版本
│   └── release/                  # 发布版本
│       └── bundle/               # 安装包
│
├── Cargo.toml                    # Rust依赖配置
├── Cargo.lock                    # 依赖锁定文件
├── tauri.conf.json               # Tauri应用配置
├── build.rs                      # 构建脚本
├── README.md                     # 项目说明文档
├── CLAUDE.md                     # 业务需求文档
└── AGENTS.md                     # 开发指南
```

---

## 开发指南

### 开发环境配置

#### 克隆仓库
```bash
git clone <repository-url>
cd s7_SQLServer
```

#### 安装依赖
```bash
# 安装Rust工具链
rustup update stable

# 安装Tauri CLI（可选）
cargo install tauri-cli
```

#### 运行开发服务器
```bash
cargo tauri dev
```

---

### 添加Tauri命令

**步骤：**

1. 在 [src/commands.rs](src/commands.rs) 中定义新命令：
```rust
#[tauri::command]
pub async fn my_new_command(param: String) -> Result<String, String> {
    // 实现逻辑
    Ok(format!("Processed: {}", param))
}
```

2. 在 [src/main.rs](src/main.rs) 中注册命令：
```rust
tauri::Builder::default()
    .invoke_handler(tauri::generate_handler![
        commands::my_new_command,  // 添加这里
        // ... 其他命令
    ])
```

3. 在前端调用：
```javascript
const result = await invoke('my_new_command', { param: 'test' });
```

---

### 代码规范

#### Rust代码
```bash
# 格式化代码
cargo fmt

# 代码检查
cargo clippy -- -D warnings

# 运行测试
cargo test
```

### 数据库管理

#### 本地SQLite位置
- **Windows**: `C:\Users\<用户名>\AppData\Local\s7_sqlserver\app.db`
- **Linux**: `~/.local/share/s7_sqlserver/app.db`
- **macOS**: `~/Library/Application Support/s7_sqlserver/app.db`

#### 备份数据库
```bash
# Windows PowerShell
Copy-Item "$env:LOCALAPPDATA\s7_sqlserver\app.db" "backup.db"

# Linux/macOS
cp ~/.local/share/s7_sqlserver/app.db backup.db
```

#### 重置数据库
删除 `app.db` 文件后重启应用将自动创建新数据库

---

## 性能指标

基于实际测试（网络延迟 10-30ms，局域网环境）：

| 操作类型 | 数据类型 | 数据大小 | 读取时间 | 写入时间 |
|---------|---------|---------|---------|---------|
| Bool | 布尔值 | 1字节 | 17.85ms | 49.14ms |
| Word | 无符号整数 | 2字节 | 11.37ms | 12.60ms |
| Real | 浮点数 | 4字节 | 10.77ms | 9.47ms |
| String (GBK) | 中文字符串 | 254字节 | 21.09ms | 23.53ms |
| DTL | 时间戳 | 12字节 | 31.47ms | 28.88ms |

### 性能优化建议
- **轮询间隔**：建议 ≥ 50ms，避免PLC过载
- **批量读取**：使用 `read_db()` 批量读取DB块数据
- **高频操作**：优先使用 Bool、Word、Real 等小型数据类型
- **网络优化**：确保PLC与服务器在同一局域网内
- **SQL Server**：使用索引优化查询（Barcode、RespTime字段）

## 更新日志

### v1.0.0 (2025-12-07)

#### 新功能
- ✅ 基于 Tauri 2 的跨平台桌面应用
- ✅ 用户角色权限管理系统（管理员/普通用户）
- ✅ 多PLC配置与连接管理
- ✅ 多SQL Server数据库配置管理
- ✅ 实时连接状态监控（可视化指示灯）
- ✅ 系统托盘集成

#### PLC通信
- ✅ 西门子 S7-1200/1500 PLC支持
- ✅ 完整数据类型支持（Bool、Word、Int、DWord、DInt、Real、String、WString、DTL）
- ✅ GBK编码中文字符串支持
- ✅ 异步数据读写

#### 业务逻辑
- ✅ 涂胶设备数据采集业务流程
- ✅ 布线设备双PLC协同业务流程
- ✅ 本地SQLite日志记录
- ✅ 数据监控仪表板（分页、检索、过滤）

#### SQL Server集成
- ✅ 异步数据库连接
- ✅ 参数化查询（防SQL注入）
- ✅ 事务管理
- ✅ 自动重连机制

#### 用户界面
- ✅ 现代化Web界面
- ✅ TAG标签配置管理
- ✅ 数据检索与多条件过滤
- ✅ 响应式布局

