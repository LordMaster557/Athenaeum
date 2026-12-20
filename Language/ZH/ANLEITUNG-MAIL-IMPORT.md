# 指南：邮件导入（IMAP）与 Outlook/Thunderbird 之问

状态：2026 年 12 月 19 日。**状态：已内置，但此处未测试** – 没有真实的测试邮箱访问页可用。导入刻意只是**选项**，必须由你自己明确、有意识地启用。本指南描述如何做到，并记下应用计划中的内容。

## 1. 为何是选项而非默认

邮件是私密数据。Athenaeum 不得从邮箱拉取用户未亲自放行的任何内容。因此：

- `athenaeum.toml` 中没有 `[mail]` 节时，导入**完全禁用**（无按钮、无轮询、无连接）；
- **密码绝不写在配置文件里**；
- 只导入用户有意识拉取的内容（按钮）或已启用的后台轮询拉取的内容 – 两者都要求 `aktiv = true`。

## 2. 启用（有意识且明确）

1. 在 `athenaeum.toml`（Pi 上：`daten/athenaeum.toml`）中补充该节 – 只有无关键的日程数据：

   ```toml
   [mail]
   aktiv = true
   imap_server = "imap.example.org"   # 提供商的，绝非陌生
   port = 993                          # 993 = TLS，143 = STARTTLS
   sicher = "tls"                      # 或 "starttls"
   ordner = "INBOX"
   benutzer = "du@example.org"
   abstand_sekunden = 900              # 后台轮询，最小 60
   ```

2. 重启服务（`sudo systemctl restart athenaeum`）。
3. **密码** – 两个来源之一，环境变量获胜：
   - `ATHENAEUM_MAIL_PASS` 作为环境变量；Pi 上干净地作为权限 `600` 的独立文件（例如 `/etc/athenaeum/mail.pass`，经 systemd 单元的 `EnvironmentFile=`），绝不以明文进入仓库；
   - 或界面中的按钮 **„立即收取邮件“**：缺密码时，一张玻璃卡带密码字段询问，并**只记在本次服务器运行的 RAM** 中。重启后即消失。
4. 按按钮或等待：未读邮件成为文档（每文档附件，邮件文本为全文），邮件本身留在原处并标记为已读。一个 merkliste（消息 ID）防止重启后重复导入。

## 3. 数据保护提示（重要，应用中也写明）

- 邮件离开自己基础设施**只**在去自己 Pi 的路上，以及（若配置）去自己的 pCloud 备份目标；
- 无云导入、无第三方上传；配置不携带秘密；
- 只想导入特定文件夹的人相应设置 `ordner`；
- 只导入被主动拉取的内容 – 导入在邮箱中**不删除、不移动**任何内容。

## 4. Outlook 与 Thunderbird：我们如何拿到数据？

**我们的路是 Thunderbird：** 导入和读取走自己 Thunderbird 配置的本地 mbox 文件 – **无需账户和密码**，因为 Thunderbird 已经同步邮箱，数据以纯文件形式在前。这符合基本思想：自己的数据、自己的硬件、游戏中没有陌生账户。

**Outlook 自明地仍然可能** – 可能性存在且有文档（下）– 但本机上未安装，因此也不被带走。简答：**Thunderbird 无密码自读**，Outlook 只靠运行时环境帮忙。

### Thunderbird（本机存在）

- 配置位于 `%APPDATA%\Thunderbird\Profiles\<profil>.default-release\`；
  子文件夹 `ImapMail\<konto>\` 每账户每文件夹含 **mbox 文件**（如 `INBOX`、`Sent`）：纯文本，附件为 MIME。
- **无需密码：** mbox 是纯文本格式；Thunderbird 保持账户同步，文件因此是当前的。客户端可以直接读这些文件（解析 MIME、提取附件）并上报给自己的 Pi – 完全不需要 IMAP 凭据。

### Outlook（本机未安装）

- **经典 Outlook：** 数据在 `.ost`/`.pst` 中，非文本。无密码访问经 **COM 接口**（Outlook 对象模型），只要 Outlook 运行且已登录；或 PST 库用于离线文件。
- **新 Outlook：** 不再有本地存储（基于网页）；只经 Graph API 加 OAuth – 那是带云引用的有意额外力气，比什么都更接近基本思想（“本地主权”）。

### 对应用（计划中，未构建）

- **主源 Thunderbird-mbox**（无密码、本地、无账户）– 有文档且期望的路；
- **Outlook-COM**（只经典 Outlook，只在其运行时）作为自明的可能性保留，但此处未安装；
- **每账户每文件夹的明确 opt-in** 在应用选项中，带清晰数据保护提示：只本地读取、用户放行的文件夹被传输 – 且只到自己的 Pi；无云、无第三方；随时可撤销和删除；
- IMAP 路作为无本地客户端的服务器的替代保留。

## 5. 在自己 TB 配置中的已证明读取测试（12 月 19 日）

用 `examples/tbtest.rs`（只读，不写配置）读出了自己的 Thunderbird 配置：

    cargo run -p athenaeum-server --example tbtest
    cargo run -p athenaeum-server --example tbtest -- --extrahieren <ordner>

自己配置上的结果：**121 封邮件和 106 个附件**，跨七个账户/文件夹读出（例如 `imap.one.com/Sent` 带转账和 OpenPGP 块作为命名附件）。路“从 Thunderbird 取邮件和附件，无账户和密码”由此**已证明**；到 Pi 的交接（应用或助手）是下一步。

## 6. 一个按钮，两只手：网页 GUI 和应用中的 „立即收取邮件“

按钮 **„立即收取邮件“** 刻意是*单个*任务 – 无论在网页 GUI 还是（稍后）应用中。谁执行，状态决定：

0. **顺序：** 按钮总是先固定任务；是否以及谁执行，状态只在之后决定。任务**在队列中等待**直到运行器取走 – 即使你先关闭 GUI。
1. **服务器自己能（IMAP 配置加密码）吗？** 那它直接拉邮件（第 2 节）– 状态消息报数字。
2. **否则任务去运行器** – 有 Thunderbird 配置的机器（助手或稍后应用）：按钮在服务器上设任务；运行器取走、读取放行的 mbox 文件夹并把附件加邮件文本交回 `/api/mail/uebernehmen`；服务器经已知 ingest 管道拉入（结构、规则、AI 建议，像任何其他文档一样）。

启动运行器（在有 TB 配置的机器上）：

    cargo run -p athenaeum-server --example tbtest -- --helper http://<pi>:8420
    # 第一次刹车运行：
    cargo run -p athenaeum-server --example tbtest -- --helper http://<pi>:8420 --einmal --limit 2

运行器每目标记一个 merkliste（`%APPDATA%\Athenaeum\tbhelper\state-<ziel>.txt`），因此不会重复到达；只写在那里 – 绝不写进 TB 配置。网页 GUI 状态行在按钮按下后报告服务器自己拉取还是任务交给运行器（包括尚无运行器在线时的提示）。导入的邮件另获自己的**邮件栏在头部下方**：邮箱作为芯片从左到右立在那里；一次点击把整个视图切换到该邮箱（左侧 „All documents“ 再次抬起，芯片第二次点击也是）。芯片显示账户的**邮件地址**（助手从账户最新 INBOX 邮件确定）；不确定处显示账户名。文档列表中导入的邮件带芯片 „✉ Mail“ 加账户和文件夹作为提示。若无运行器在线且 IMAP 配置了但无密码，GUI 提供密码作为**逃生** – 中止仍让任务留在队列。

**两只手的数据保护提示：** 运行器只传输本地读取的、有意识放行的文件夹内容 – 只到自己的 Pi；无云、无第三方；撤销和删除随时可能（从 merkliste 移除文件夹或在 GUI 删除文档）。

## 7. 第一次测试运行（邮箱一空即可）

1. 设 `[mail]`，重启服务；
2. 按钮 „立即收取邮件“，在对话框输密码（RAM）；
3. 读状态行：未读/接管/跳过；
4. 检查新文档（标题 = 主题或附件名，无主题的邮件带占位符 „(ohne Betreff)“，全文 = 邮件文本），像平常一样接受/拒绝建议；重复键保持原始主题，因此同一天两封无主题邮件不会粘在一起；嵌套的 Thunderbird 子文件夹作为 `Unter/Ordner` 拉入存放 – 每个文件夹名逐段做路径安全化，客户端的结构在服务端镜像自身；
5. 检查邮箱：邮件以已读立着，什么都不缺。

*本指南刻意诚实：这里没有任何内容against 真实邮箱测试过。代码已构建且错误路径已检查（无密码、无服务器、错文件夹），真实运行仍待进行。*