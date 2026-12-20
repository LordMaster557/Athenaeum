# 指南：PDF 工具

截至 2026 年 12 月 20 日。路线图 F 点：切出页面、重排并把文档串起来 – 用服务器上的 `qpdf`，结果作为新文档进入管道。

## 三个工具

1. **分割：** 输入页范围（`1-3`、`4-end`、`2-`）并分割 – 由此产生新文档“… – Seiten 1-3”。
2. **重排：** 输入页列表（`3,1,2`）– 排序、缩短或扩展；结果叫“… – umgebaut”。
3. **合并：** 在字段“Weitere Dokumente suchen”中输入标题并点击命中 – 每次点击把号码挂上（逗号分隔，可手工重排），然后**合并**；文档按此顺序串成“Zusammenführung (n Dokumente).pdf”。

三者都运行在 PDF 上；对其他文件格式服务器会平静报告工具只对 PDF 工作。

## 基本思想

**原件保持不被触碰：** 每个工具产生自己的文档，有自己的哈希、文本层、规则和建议。重复由管道识别 – 谁两次运行同一剪切工具，会得到现有文档。

## 技术

- 端点：`POST /api/pdf/teilen`、`POST /api/pdf/umbauen`、`POST /api/pdf/zusammenfuehren`（JSON 带 `id`/`seiten` 或 `ids`）。
- 底下：`qpdf --empty --pages <Datei[n] [Seiten]> -- <Ziel>`；目标字节直接进入 `ingest::ingest`。
- 工作文件位于服务器 temp 文件夹，导入后移除。
- 服务器前提：`qpdf`（Debian/Raspberry Pi：`sudo apt-get install -y qpdf`；Windows 开发：经 choco/scoop 或安装包）。

## 界面

详情列只显示**PDF-Werkzeuge**节，仅对 PDF：页字段（分割/重排共用字段）、合并 ID 字段，和每工具运行两次确认。新文档在列表刷新后出现。

## 展望

稍后阶段：剪切前预览页数（qpdf 能供页数）和页缩略图条，用于按点击选择而非按数字输入。在此之前：数字字段，诚实且精确。