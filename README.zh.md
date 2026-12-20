<p align="center">
  <img src="crates/athenaeum-server/ui/icon.png" alt="Athenaeum" width="96">
</p>

<h1 align="center">Athenaeum</h1>
<p align="center"><em>雅典娜图书馆 – 文字遗产的守护者。</em><br>
本地优先的文档管理：一切留在你自己的硬件上。</p>

<p align="center">
  <a href="README.de.md">Deutsch</a> ·
  <a href="README.md">English</a> ·
  <a href="README.zh.md"><strong>中文</strong></a> ·
  <a href="README.ja.md">日本語</a>
</p>

---

Athenaeum 是面向个人用户和小型办公室的自托管文档管理。文档、邮件和扫描进入你自己的库 –
OCR、全文搜索、规则和可选的本地 AI 模型都在你的硬件上工作。**无云、无遥测、无订阅。**

## 为什么选择 Athenaeum

| | Athenaeum | 云文档管理器 |
|---|---|---|
| 数据位置 | 你的服务器或 PC – 一切不出门 | 供应商服务器，常在海外 |
| 成本 | 一次性，MIT 许可 | 按席位按月订阅 |
| 遥测 | 无，由构造决定 | 使用数据，常共享 |
| 搜索与 OCR | 本地（tesseract + FTS），规则优先 | 供应商侧，离线常受限 |
| AI | 可选本地模型（Ollama）；仅建议 | 供应商云模型，有时自动 |
| 邮件 | 你自己的邮箱（Thunderbird mbox 或 IMAP） | 带账户访问的连接服务 |
| 退出 | 迁移捆绑包 + 加密备份，始终属于你 | 导出墙、锁定格式 |

## 功能

- **采集与整理** – 上传、无驱动扫描仪拉取（eSCL）、邮件导入；归档、数据库和确定性规则保持库整洁。
- **搜索与阅读** – 本地全文搜索（FTS）、OCR 文本层、页面预览、逐文档详情视图。
- **规则与可选 AI** – 关键词规则优先；Ollama 模型仅作为确认队列中的建议，从不自动。
- **PDF 工具** – 拆分、重建和合并（qpdf）；结果成为自己的文档。
- **主权** – 主密码、加密备份、迁移捆绑包。
- **四种语言** – 界面、文档和安装器：德语、英语、中文、日语。

## 获取

- **Windows 安装（向导）：** `Athenaeum-Setup.exe` – 七个步骤，第一页选择语言，
  工具检查带可见的 winget 补齐，实时日志。
- **便携：** 解压 `Athenaeum_v1.0.0_portable.zip`，双击 `Athenaeum-Start.cmd` –
  含首次启动语言选择。
- **文档：** `Doku/Doku-Check.pdf`（所有语言在 `Doku/Language/`）。

## 许可

MIT – 见 `LICENSE`。构件校验和：`RELEASE-NOTES_v1.0.0.md`。