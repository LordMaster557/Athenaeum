# 指南：配置参考

截至 2026 年 12 月 20 日。所有杠杆在一个地方：基础配置、机器文件和 PC 配置，带意义和默认值。

## athenaeum.toml（数据文件夹中的基础配置）

| 键 | 意义 | 默认 |
|---|---|---|
| `port` | 服务器听的端口 | `8420` |
| `bind` | 听的接口 | `0.0.0.0` |
| `data_dir` | 数据文件夹（DB、归档、配置） | `daten` |
| `bibliothek_pfad` | 文档文件夹结构的主 place；change 在 start 时 pull 过来 | `data_dir/bibliothek` |
| `mail_pfad` | 邮件库的 root（`<address>/<folder>`）；change pull 过来 | `data_dir/Mails` |
| `watch_dirs` | 带 auto-ingest 的 watch 文件夹 | `["eingang"]` |

### [ocr]

| 键 | 意义 | 默认 |
|---|---|---|
| `tesseract` | 二进制文件的路径 | `tesseract`（PATH） |
| `sprachen` | 语言识别 | `deu+eng` |

### [ai]（本地 AI，见 ANLEITUNG-KI.md）

| 键 | 意义 | 默认 |
|---|---|---|
| `aktiv` | 自动 tags/摘要仅与本地 Ollama | `false` |
| `basis_url` | 主实例（PC） | `http://127.0.0.1:11434` |
| `basis_url_fallback` | 第二地址（如 Pi），若第一 silent | 空 |
| `modell` | 主实例上的模型 | `llama3.2` |
| `modell_fallback` | fallback 地址上的模型；空 = 如 `modell` | 空 |
| `kontext_zeichen` | 多少文档文本 go 到模型 | `1500` |

### [mail]（时间表，刻意无秘密）

| 键 | 意义 | 默认 |
|---|---|---|
| `aktiv` | 导入按钮加后台轮询 | `false` |
| `imap_server`、`port`、`sicher`、`ordner`、`benutzer` | 邮箱时间表 | – / `993` / `tls` / `INBOX` / – |
| `abstand_sekunden` | background poll 的距离 | – |

密码 come 从 `ATHENAEUM_MAIL_PASS` 或 UI 的 in-memory prompt，and 从不 leave RAM。

### [[regeln]]（自动规则）

`schluesselwoerter`（list）、`typ`（optional）、`bereiche`（list）。空 = built-in standards；一旦 an entry stands，list 完全 replaces standards。

### [scan]（无驱动扫描路径）

| 键 | 意义 | 默认 |
|---|---|---|
| `aktiv` | 扫描端点和 UI 按钮 | `false` |
| `gerät` | 设备 URI，如 `escl:http://…` | – |
| `quelle` | `ADF` 或 `Flatbed` | – |
| `format` | `pdf`（推荐）或 `png` | `pdf` |
| `auflösung` | dpi | – |

## athenaeum-lokal.toml（机器文件，胜过基础配置）

由应用/服务器书写；包含机器偏差：

- `imap_konten`：外部邮箱的 list（`name`、`server`、`port`、`sicher`、`ordner`、`benutzer`、`passwort`、`aktiv`）– 后台获取无运行器；密码刻意在这个家庭网络文件里。
- `[scan]`、`[backup]`、`[master]`：如相应指南（`ANLEITUNG-SCANNER.md`、`ANLEITUNG-BACKUP.md`、`ANLEITUNG-SICHERHEIT.md`）。

## scripts/backup.toml（计划器的 PC 配置）

`zeit`（HH:mm）、`taeglich`（this machine 作 daily runner）、`bei_anmeldung`、`ziel`（计划器 view）、`server_url`（from 哪里 jobs fetch 配置和归档）。Changes 由计划器 only 后一次 run 的 `backup-plan.ps1` 才 taken over。

## 配置的基本规则

- 什么都不烧进二进制：路径、端口、模型 – 全在这里。
- 秘密：邮件密码仅经 RAM/环境；IMAP 密码仅在机器文件；备份秘密在主密码之后。
- 库和邮件的路径更改在启动时迁移过来 – 你不必事后手工重排。