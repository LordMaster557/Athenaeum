# 设置扫描仪 – 无需驱动（HP OfficeJet 等）

Athenaeum 通过**网络拉取**从扫描仪获取扫描（eSCL/AirScan，基于 HTTP）——**不安装任何制造商驱动**，服务器上或客户端 PC 上都不装。正因如此，该路径之后在 Windows 应用中 1:1 工作：应用调用同一个服务器按钮，服务器从打印机拉取。

## 工作原理

- 服务器运行 `scanimage`（来自包 `sane-airscan`），使用形如 `escl:http://<scanner-ip>:<port>` 的设备 URI——这是通过 HTTP 的 eSCL/WS-Scan，不是驱动路径。
- 扫描首先进入**暂存区**（`daten/scan-zwischenablage`），经校验后才原子地放入监视文件夹（`eingang/`）；ingest 管道从那里拉入（OCR、FTS、建议）。
- 机器过载时（"Device busy"，例如 ADF 仍被占用），服务器稍等并重试；每次失败都会向 `daten/scan-fehler.log` 写一行——疑惑时的第一本通讯录。

## 前提条件

1. 打印机和服务器在**同一网络**（HP OfficeJet Pro 8610 或类似的 eSCL 设备；eSCL/WS-Scan 在 HP 上通常出厂即启用——必要时在打印机的网页界面中检查网络设置）。
2. 服务器上：`sudo apt-get install -y sane-airscan`——提供 `scanimage` 及 eSCL 后端。仅此而已。
3. 可选：让打印机 IP 为人所知（`escl:http://10.27.10.x:…`）。

## 配置（Config）

在 `athenaeum.toml`（数据文件夹）中，文件末尾的节：

```toml
[scan]
aktiv = true
gerät = "escl:http://192.0.2.30:80"   # 示例；下文确定
quelle = "ADF"                          # 默认；每次调用可选
format = "pdf"                          # pdf（推荐）或 png
auflösung = 300
```

之后：`sudo systemctl restart athenaeum`。

**确定设备 URI：** 在服务器上运行 `scanimage -L`——输出的设备行（例如 `device \`escl:http://…' said …`）包含 URI；把反引号之间的部分填入 `gerät`。

## 操作

- **网页界面：** 按钮“从进纸器获取”（ADF）和“从玻璃板读取”（平板）调用 `POST /api/scan?quelle=ADF` 或 `?quelle=Flatbed`；来源每次调用可选，配置只是默认值。
- **应用：** 菜单带/界面中相同的按钮——应用本身不需要驱动也不需要扫描仪库，它只与服务器通话。
- 扫描的文档像平常一样出现在列表中：OCR 文本、建议、区域/类型——扫描标题由 AI 自动设置。

## 故障排查

| 症状 | 第一检查点 |
|---|---|
| “Scanner ist nicht aktiviert” | `[scan] aktiv = true` 且服务已重启？ |
| “Kein Scanner-Gerät konfiguriert” | `gerät` 已设置？URI 来自 `scanimage -L`？ |
| “scanimage startet nicht” | 包 `sane-airscan` 已安装？ |
| “Device busy” | ADF/玻璃板被占用或打印任务活跃——重试生效；日志：`daten/scan-fehler.log` |
| 扫描无输出 | 检查暂存区，然后检查服务的 ingest 日志 |

## 为何无需驱动？

驱动是客户端的维护负担：每台机器、每个系统版本、每个打印机固件。eSCL 是网络协议：服务器与打印机通话，每个客户端与服务器通话。由此项目保持其基本承诺——**一切本地、维护少、对陌生的手也便携**。