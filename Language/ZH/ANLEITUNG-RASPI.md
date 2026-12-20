# 指南：在 Raspberry Pi 上安装

截至 2026 年 12 月 20 日。我们自己的 RasPi（Pi 5，“Raspi-Guard”）就这样立着；任何 Ubuntu-/Debian 基机器都类似工作。

## 前提条件

- Raspberry Pi OS 64 位（Bookworm 或更新），Python 不需要。
- 工具：`sudo apt-get install -y poppler-utils tesseract-ocr tesseract-ocr-deu sane-airscan qpdf`（预览、OCR、扫描仪、PDF 工具）– `libreoffice` 仅用于 Office 预览。
- Rust：`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`。

## 数据与配置

1. 创建数据文件夹：`sudo mkdir -p /srv/athenaeum/daten`，并让服务用户拥有它。
2. 把 `athenaeum.toml` 放进数据文件夹（基础配置）；机器偏差由应用/服务器写进 `athenaeum-lokal.toml`（同一文件夹），它胜过基础配置。
3. 邮件库在数据文件夹之外？那就设置 `mail_pfad`；备份流无论如何带走该库。

## 构建与服务

```bash
cd Athenaeum
cargo build --release
```

 systemd 单元 `athenaeum`（节选）：

```ini
[Service]
WorkingDirectory=/srv/athenaeum
ExecStart=/srv/athenaeum/target/release/athenaeum-server
Restart=on-failure
User=<service-user>

[Install]
WantedBy=multi-user.target
```

然后 `sudo systemctl daemon-reload`、`sudo systemctl enable --now athenaeum`。在端口 8420 可达（`http://<pi>:8420`）。

## 防火墙与网络

在家庭网络打开端口 8420（`sudo ufw allow 8420/tcp`），不要向外转发：服务器信任网络，但不需要公共网关。打印机在同一网络，用于无驱动扫描路径（`ANLEITUNG-SCANNER.md`）。

## Pi 作为 AI 后备源

Ollama 在 Pi 上只作较慢的后备源；主源是 PC（见 `ANLEITUNG-KI.md`）。配置：`[ki] basis_url` 设到 PC URL，后备 URL 留在这里。

## 应用更新

更新仓库、`cargo build --release`、`sudo systemctl restart athenaeum`。数据文件夹和配置保持原样 – 这就是全部把戏：更新和数据是分开的世界。