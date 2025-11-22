# Win Firewall Manager

一个使用 Rust 编写的 Windows 防火墙管理工具，提供图形界面来管理应用程序的网络访问权限。

## 功能特性

- 🚫 **批量阻止**：选择目录，递归扫描并阻止所有 .exe 文件的网络访问
- 🔓 **批量解除**：支持单个或批量解除阻止应用程序
- 📋 **规则管理**：显示已阻止的程序列表，支持选择和批量操作
- 🔄 **双向同步**：与 Windows 防火墙规则实时同步
- 💾 **本地存储**：规则信息持久化保存
- 🖥️ **中文界面**：友好的中文图形界面

## 技术架构

- **语言**：Rust 2024 Edition
- **GUI 框架**：eframe + egui
- **防火墙管理**：通过 PowerShell 命令调用 Windows Firewall API
- **文件存储**：JSON 格式本地存储
- **字体支持**：自动加载微软雅黑字体

## 项目结构

```
win-firewall/
├── src/
│   ├── main.rs          # 主程序和 GUI 界面
│   ├── firewall.rs      # 防火墙规则操作
│   ├── storage.rs       # 本地数据存储
│   └── utils.rs         # 工具函数（目录扫描）
├── build.rs             # Windows 资源文件编译
├── Cargo.toml           # 项目配置和依赖
└── 需求文档.md          # 原始需求文档
```

## 安装与运行

### 环境要求

- Windows 操作系统
- Rust 1.75+ (推荐使用最新版本)
- PowerShell (Windows 内置)

### 编译运行

```bash
# 克隆仓库
git clone https://github.com/cctyl/win-exe-networkl-block.git
cd win-exe-networkl-block

# 编译运行
cargo run --release
```

### 编译为可执行文件

```bash
# 生成 release 版本可执行文件
cargo build --release

# 可执行文件位于 target/release/win-firewall.exe
```

## 使用方法

### 1. 阻止程序网络访问

1. 点击 **"选择目录并阻止"** 按钮
2. 选择包含可执行文件的目录
3. 程序会自动递归扫描该目录下的所有 .exe 文件
4. 为每个程序创建出站和入站防火墙规则，阻止其网络访问

### 2. 管理已阻止的程序

- **查看列表**：程序会显示所有被阻止的应用程序
- **解除单个**：点击程序旁边的 **"解除阻止"** 按钮
- **批量解除**：
  - 勾选要解除的程序（支持全选/取消全选）
  - 点击 **"批量解除阻止"** 按钮

### 3. 同步功能

- **刷新列表**：从本地存储重新加载规则列表
- **从防火墙同步**：从 Windows 防火墙同步最新的规则状态

## 工作原理

### 防火墙规则管理

程序通过 PowerShell 命令管理 Windows 防火墙规则：

```powershell
# 创建阻止规则（出站和入站）
New-NetFirewallRule -DisplayName "RustWall: [程序路径]" -Direction Outbound/Inbound -Program "[程序路径]" -Action Block

# 删除防火墙规则
Remove-NetFirewallRule -DisplayName "RustWall: [规则名称]"
```

### 数据持久化

- 规则信息保存在可执行文件同目录的 `firewall_rules.json` 文件中
- 支持规则的增删改查操作
- 启动时自动加载已保存的规则

### 规则命名规范

- 出站规则：`RustWall: [程序路径]`
- 入站规则：`RustWall: [程序路径] (Inbound)`
- 所有规则都带有 `RustWall:` 前缀，便于识别和管理

## 依赖库

- `eframe` (0.29.1) - GUI 框架
- `rfd` (0.15.0) - 文件对话框
- `walkdir` (2.5.0) - 目录遍历
- `anyhow` (1.0) - 错误处理
- `serde` (1.0) + `serde_json` (1.0) - JSON 序列化
- `winres` (0.1) - Windows 资源文件编译（build 依赖）

## 注意事项

- **管理员权限**：某些情况下可能需要管理员权限才能修改防火墙规则
- **安全考虑**：程序只会阻止带有 `RustWall:` 前缀的规则，不会影响其他防火墙规则
- **备份建议**：重要系统建议在使用前备份防火墙配置
- **兼容性**：仅支持 Windows 系统

## 开发说明

### 项目特点

- **轻量级设计**：无外部依赖，原生 Rust 实现
- **简单易用**：直观的图形界面，操作简单
- **高性能**：Rust 语言保证的性能和安全性
- **可扩展**：模块化设计，易于扩展功能

### 构建说明

项目包含 Windows 资源文件配置 (`build.rs`)，用于设置程序图标和清单文件。

## 许可证

本项目采用 MIT 许可证。

## 贡献

欢迎提交 Issue 和 Pull Request 来改进这个项目。