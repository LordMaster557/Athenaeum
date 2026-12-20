# 指南：AI – Ollama 与推荐模型

截至 2026 年 12 月 20 日。基本规则不变：一切本地、无云、无遥测 – 因此模型在自己的设备上运行，绝不在陌生手中的服务里。

## Ollama 从何而来

- 从 `ollama.com` 下载（Windows、macOS、Linux），或在 Pi 上 `curl -fsSL https://ollama.com/install.sh | sh`。
- 之后 `ollama serve`（或服务）并拉一个模型，例如 `ollama pull qwen2.5:7b-instruct-q4_K_M`。

## 推荐模型（Qwen 家族）

- **`qwen2.5:7b-instruct-q4_K_M`** – 安静的妥协：金额、期限和案号的理解好，在 16 GB RAM 的 PC 上流畅运行。
- **`qwen2.5:3b-instruct-q4_K_M`** – 用于较弱硬件和 Pi 作为 fallback：更快、稍粗，但总体上可靠。
- 更大的只有硬件扛得住且建议队列真有活干时才试。

## 为何模型不随附

权重以 GB 计，因此既不能放进 binary 也不能放进仓库 – 且随附会把每个网络封锁和每个许可问题集于一身。因此：一条命令安装（`ollama pull …`）加这里的推荐，让从零到可识别建议的路在两行里。应用本身不带模型，它只与 URL 通话。

## 与 Athenaeum 的连接

配置在数据文件夹（`athenaeum.toml`），节 `[ki]`：

```toml
[ki]
aktiv = true
basis_url = "http://127.0.0.1:11434"   # 主源：这台 PC
fallback_url = "http://192.0.2.10:11434"  # Pi 作为较慢 fallback
modell = "qwen2.5:7b-instruct-q4_K_M"
```

- **信任级别：** AI 效应作为建议落入确认队列；自动模式刻意不设（用户决定）。
- **规则先行：** 确定性关键词规则立即且免费运行；模型接手灰色地带和命名工作。
- **随时可换：** `basis_url`/`fallback_url` 和 `modell` 是配置，不是构建 – PC ↔ Pi 的切换是一条记录，不是改造。