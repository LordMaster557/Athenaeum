<div align="center">

# 🦉 Athenaeum

**本地优先的文档管理 – 在你自己的硬件上安家，和你自己的文档在一起。**

Built with Rust · Axum · Tauri 2 · SQLite

[![Version](https://img.shields.io/badge/version-1.0.2-d4af6a?style=for-the-badge)](https://github.com/LordMaster557/Athenaeum/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%20x64-444444?style=for-the-badge)]()
[![Rust](https://img.shields.io/badge/Rust-stable-ce9178?style=for-the-badge)]()
[![Axum + Tauri](https://img.shields.io/badge/axum%20%2B%20tauri-2-6a5acd?style=for-the-badge)]()
[![License](https://img.shields.io/badge/license-MIT-d4af6a?style=for-the-badge)](LICENSE)
[![Made with love](https://img.shields.io/badge/made%20with-%E2%99%A5-c8102e?style=for-the-badge)]()

[🇬🇧 English](README.md) · [🇩🇪 Deutsch](README.de.md) · **🇨 中文** · [🇯🇵 日本語](README.ja.md)

### ⬇ 下载

[![Download the latest release](https://img.shields.io/badge/%E2%AC%87%20%E4%B8%8B%E8%BD%BD-Athenaeum%20v1.0.2-d4af6a?style=for-the-badge&logo=github&logoColor=white)](https://github.com/LordMaster557/Athenaeum/releases/latest)

本发布包含四个部分：
`Athenaeum-Setup.exe`（七步向导，第一页选择语言） · `Athenaeum_v1.0.2_portable.zip`（解压文件夹，双击 `Athenaeum-Start.cmd`，完成） · `Athenaeum_v1.0.2_Source-Code.zip`（完整源码） · `Doku\`（四语言手册）

</div>

---

## 为什么是 Athenaeum？

多年来 Windows 和网上都有文档管理器 – 而它们大多把你的文书送到别人的服务器，按月收费，并在你工作时监听回家。文件落在陌生人的云里，搜索活在供应商机器上，而“整理”你文档的 AI 跑在你看不见的地方。与此同时，你自己的库没有一个真正属于你的家。

Athenaeum 是相反的选择：一个自托管文件夹，把一切离线保存在你的机器上 – 库、全文搜索（FTS5）、OCR 文本层、确定性规则，以及如果你愿意的本地 AI 模型（Ollama），它只*建议*进入确认队列。邮件来自你自己的邮箱（Thunderbird mbox 无密码，或你配置的 IMAP）；扫描通过 eSCL 无驱动到达；PDF 用 qpdf 拆分、重建和合并。无账户、无遥测、无订阅。一个文件夹，双击，完成。

名字说明一切：*Athenaeum* 是拉丁语的雅典娜图书馆 – 我们构建这款应用的意义：把文字遗产保存得安全、可找、属于你。简单，没有花哨，专注于本质：你的文档。

---

## 🎨 外观

Athenaeum 带一种沉静的 house look – glass-dark 表面配 gold  accents – 并在界面和文档中说 Deutsch、English、中文 和 日本語。柱上的猫头鹰是 mark；库是 shelf。

|  开始 – 库与邮件栏  |  应用与文档、帮助  |
|:---:|:---:|
| ![Start](Screenshots/Athenaeum-Web-GUI.png) | ![App](Screenshots/Athenaeum-App-Dokus.png) |

|  应用与 LLM 建议  |  柱上的猫头鹰  |
|:---:|:---:|
| ![Vorschau](Screenshots/Athenaeum-App-LLMs.png) | ![Icon](Screenshots/Athenaeum-Logo.png) |

整个界面跟随你选择的语言 – 安装向导在第一页询问。

---

## ✨ 功能

<table>
<tr>
<td width="50%" valign="top">

### 📥 采集与邮件
- 拖放或文件对话框上传，sha256 重复检查
- 无驱动扫描仪拉取（eSCL/AirScan，ADF 或平台，pdf 或 png）
- 从 Thunderbird 配置（mbox，无密码）或 IMAP 导入邮件
- 邮件成为带附件和全文的文档；每邮箱一条邮件栏
- 归档、数据库和确定性规则保持库整洁

### 🔍 搜索与阅读
- 本地全文搜索（FTS5）带摘录
- tesseract 的 OCR 文本层（默认 deu+eng）
- 页面预览（首页为 png）、逐文档详情视图
- 区域和类型，改名、合并、删除
- 搜索、建议和历史留在你的机器上

</td>
<td width="50%" valign="top">

### 🧠 规则与可选 AI
- 确定性关键词规则优先，免费且立即
- 本地 Ollama 模型仅建议进入确认队列 – 从不自动
- 主源和备用源（PC ↔ Pi）可换，无需重建

### 📄 PDF 与链接
- 拆分、重建和合并 PDF（qpdf）；结果成为自己的文档
- 文档间链接，手工维护，双向有效

### 🛡️ 主权
- 主密码（AES-256-CBC + HMAC-SHA256，encrypt-then-MAC）
- 加密备份和迁移捆绑包
- 一切随你同行 – 无 lock-in

### 🌍 语言
- 界面：德语、英语、中文、日语 – 全部四种语言均已上线
- 本 README：Deutsch · English · 中文 · 日本語

</td>
</tr>
</table>

---

## 📥 安装

**方式 1 – 安装器：** 运行 `Athenaeum-Setup.exe`。向导询问目标文件夹，检查工具（tesseract、poppler、qpdf、sane-airscan）并为缺失者提供可见的 winget 补齐；安装服务器、应用、配置和快捷方式，可选启动服务器。

**方式 2 – 便携：** 解压 `Athenaeum_v1.0.2_portable.zip`，双击 `Athenaeum-Start.cmd`。首次运行询问语言，最小化启动服务器并打开应用。无安装、无管理员权限 – U 盘上完美。

**方式 3 – 从源码：** `cargo build --release`，然后 `./target/release/athenaeum-server` – 运行于 http://localhost:8420。

Athenaeum 是自包含构建：服务器可在 Windows 10/11 x64 与 Linux（例如 Raspberry Pi OS）上运行，桌面应用为 Windows x64；可选 tesseract/poppler/qpdf/sane-airscan 用于扫描和 PDF 工作。

所有个人数据（设置、数据库、归档、缓存）在服务器旁的 `daten\` 文件夹 – 移动文件夹，一切随之移动。

---

<details>
<summary><b>🛠️ 开发者：从源码构建</b></summary>

```
git clone <repo>
cd Athenaeum
cargo build --release
./target/release/athenaeum-server
# 运行于 http://localhost:8420
```

- **目标：** Rust workspace（core、server、runner）+ Tauri 2 Windows 应用；服务器是单个二进制。
- **存储：** SQLite（FTS5）加归档文件夹；导入时 sha256 重复检查。
- **OCR 与 PDF：** tesseract 作文本层，qpdf 做拆分/重建/合并，poppler 做预览。
- **扫描：** eSCL/AirScan via sane-airscan – 无驱动，无供应商工具。
- **秘密：** 主密码核心（PBKDF2-SHA256、AES-256-CBC + HMAC-SHA256、encrypt-then-MAC）。

</details>

---

## 🐞 有问题？告诉我们。

Athenaeum 没有既定的路线图 – 应用从人们实际遇到的情况生长。如果某物 crash、放错地方或感觉不对：[打开一个 issue](https://github.com/LordMaster557/Athenaeum/issues)；德语和英语都欢迎。一张截图加复现步骤帮助很大。

功能愿望也住在同一个地方。

## 📄 许可

Athenaeum 是 Open Source，基于 [MIT 许可](LICENSE)：自由使用、修改和再分发，附署名。© 2026 Athenaeum。

<div align="center">

**Athenaeum v1.0.2 · made with ♥**

我们独特家庭的一部分 – 也试试 [Auris](https://github.com/LordMaster557/Auris)，音乐播放器，和 [Captor-Sonus](https://github.com/LordMaster557/Captor-Sonus)，YouTube 下载器与排序器 – 以及你正在读的 README。

</div>