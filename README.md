# 如皋MES项目（Tauri桌面应用）

这是一个基于Tauri 2的桌面应用程序，用于连接西门子S7 PLC并将数据上传到SQL Server数据库。

## 功能特性

### 应用功能
- 用户登录验证（默认用户：admin / admin123）
- 多PLC配置管理
- 多SQL Server数据库配置管理
- 实时连接状态监控
- 可视化状态指示灯
- 密码修改功能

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

### 后端
- Rust
- Tauri 2.1
- rust-snap7 (S7协议通信)
- tiberius (SQL Server连接)
- rusqlite (SQLite本地数据库)
- bcrypt (密码加密)

### 前端
- HTML5
- CSS3
- Vanilla JavaScript

## 系统要求

### Linux
在Linux上运行需要安装以下系统依赖：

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

### Windows
在Windows上需要安装：
- Microsoft C++ Build Tools
- WebView2 (通常已预装在Windows 10/11)

### macOS
macOS通常已包含所需的系统依赖。

## 构建和运行

### 开发模式

```bash
# 安装Rust（如果尚未安装）
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 克隆项目
cd /path/to/project

# 运行开发模式
cargo tauri dev
```

### 构建发布版本

```bash
cargo tauri build
```

构建完成后，可执行文件将位于 `target/release/` 目录。

## 项目结构

```
.
├── src/
│   ├── main.rs              # Tauri主程序入口
│   ├── lib.rs               # 库入口
│   ├── app_state.rs         # 应用状态管理
│   ├── commands.rs          # Tauri命令（前后端通信）
│   ├── database.rs          # SQLite数据库操作
│   ├── plc.rs              # PLC通信模块
│   └── sqlserver.rs        # SQL Server连接模块
├── ui/
│   ├── index.html          # 前端页面
│   ├── styles.css          # 样式文件
│   └── app.js              # 前端逻辑
├── tauri.conf.json         # Tauri配置
└── Cargo.toml              # Rust依赖配置
```

## 使用说明

### 1. 登录
- 默认用户名：`admin`
- 默认密码：`admin123`
- 首次登录后建议修改密码

### 2. 配置PLC
1. 点击"配置"按钮进入配置页面
2. 在"PLC配置"标签下点击"添加PLC"
3. 填写PLC信息：
   - 名称：自定义名称
   - IP地址：PLC的IP地址
   - Rack：通常为0
   - Slot：通常为1（具体根据PLC型号）
4. 可点击"测试连接"验证配置
5. 保存配置

### 3. 配置SQL Server
1. 在配置页面切换到"SQL Server配置"标签
2. 点击"添加数据库"
3. 填写数据库信息：
   - 名称：自定义名称
   - 服务器地址：SQL Server地址
   - 端口：默认1433
   - 数据库名
   - 用户名
   - 密码
4. 可点击"测试连接"验证配置
5. 保存配置

### 4. 连接管理
1. 返回主页面
2. 查看所有配置的PLC和数据库连接状态
3. 点击"连接"按钮建立连接
4. 连接成功后状态灯变为绿色
5. 可随时断开或重新连接

### 5. 修改密码
1. 进入配置页面
2. 切换到"修改密码"标签
3. 输入新密码并确认
4. 点击"修改密码"

## 数据库说明

应用使用SQLite存储本地配置信息，数据库文件位于：
- Linux: `~/.local/share/s7_sqlserver/app.db`
- Windows: `C:\Users\<用户名>\AppData\Local\s7_sqlserver\app.db`
- macOS: `~/Library/Application Support/s7_sqlserver/app.db`

数据库包含以下表：
- `users`: 用户信息
- `plc_configs`: PLC配置
- `sqlserver_configs`: SQL Server配置

## 开发说明

### 添加新的Tauri命令

1. 在 `src/commands.rs` 中添加新的命令函数
2. 在 `src/main.rs` 的 `invoke_handler` 中注册命令
3. 在前端通过 `invoke('command_name', { params })` 调用

### 前端开发

前端代码位于 `ui/` 目录，使用原生JavaScript开发，便于快速开发和调试。

## 注意事项

1. 确保PLC和SQL Server在网络上可访问
2. 首次使用前请测试PLC和数据库连接
3. 定期备份SQLite数据库文件
4. 建议在生产环境中修改默认密码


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

## 更新日志

### v0.1.0 (2025-12-05)
- ✅ 基于Tauri 2的桌面应用
- ✅ 用户登录和权限管理
- ✅ PLC配置管理
- ✅ SQL Server配置管理
- ✅ 实时连接状态监控
- ✅ 可视化界面
- ✅ 基础PLC通讯功能
- ✅ 完整数据类型支持
- ✅ SQL Server集成
- ✅ 数据订阅功能
- ✅ 中文字符串支持（GBK编码）


