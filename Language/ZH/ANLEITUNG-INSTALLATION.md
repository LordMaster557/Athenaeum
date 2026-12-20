# 指南：安装与便携版

截至 2026 年 12 月 20 日。经安装器的安装路径作为单独阶段计划（路线图 L 点）；在此之前为手动安装。

## 手动安装（今日状态）

**服务器：** 用 Rust 构建工作区（`athenaeum-core`、`athenaeum-server`、`athenaeum-runner`）（`cargo build --release`），创建数据文件夹（如 `/srv/athenaeum/daten`），配置以 `athenaeum.toml` 放在旁边。Linux 上作为 systemd 服务运行（见 `ANLEITUNG-RASPI.md`），Windows 上作为进程。

**应用：** 从 `apps/athenaeum-app` 构建或启动 Tauri Windows 应用；它嵌入服务器 UI、自身携带邮件运行器，并带来本地遮罩（备份、迁移、安全、帮助）。

**脚本：** `scripts/backup-sync.ps1`、`backup-restore.ps1` 和 `backup-plan.ps1` 在仓库中；计划器从 `backup.toml` 创建任务计划程序任务。

## 便携版

Athenaeum 从根基上就构建为便携版：

- **什么都不烧进二进制：** 所有路径、端口和工具依赖都在配置（`athenaeum.toml` 加机器特定的 `athenaeum-lokal.toml`）中，不在程序里。
- **数据文件夹随行的：** 数据库、归档和配置放在一起，可经迁移捆绑包（`ANLEITUNG-BACKUP.md`、`MIGRATION.md`）带走。
- **应用无需安装即可用：** 应用 exe 可从程序文件夹（也可 U 盘）运行；它指向所选服务器 URL，不需要注册表强制。
- **刻意留在本地的例外：** DPAPI 凭据存储（主密码、备份密码）绑定 Windows 用户 – 在陌生系统上主密码一次性重新存放。

## 安装器（计划阶段）

安装器（路线图 L）将正好接管此结构：

1. 询问数据文件夹，带基于平台的建议（Windows：`%LOCALAPPDATA%\Athenaeum\daten`，Linux 服务：`/srv/athenaeum/daten`，Linux 桌面：`~/.local/share/athenaeum`）。
2. 经自识别从中派生库和邮件存储；项目路径仅经显式配置。
3. 注册服务器服务和应用链接；检查工具依赖（tesseract、poppler、qpdf、sane-airscan、ollama），缺失时报告。
4. 首次启动：提议设置主密码（见 `ANLEITUNG-SICHERHEIT.md`）。

在此之前适用：安装路径已记录，但是手工活 – 比承诺半成品的安装器更诚实。