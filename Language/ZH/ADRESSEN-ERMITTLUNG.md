# 指南：邮件地址确定 – 配方（供复刻与其他实现，Outlook & Co.）

邮件栏给人看地址，不给看技术性文件夹名（`imap.gmail-2.com`）。地址从哪里来、原理如何迁移到其他邮件程序 – 记录于此。

## 基本思想

自己的地址在**邮件本身**中，不在账户配置中：

- **收到的邮件**在 `To:` 字段给出自己的地址。
- **发出的邮件**（Sent/Gesendet）在 `From:` 字段给出。
- 账户配置则常含别名、显示名或服务器缩写 – 作为显示很少合适。

## Thunderbird 配方（Athenaeum-Helper，`tbtest.rs`）

1. **存放：** `Profil/ImapMail/<Konto>/…`。同服务器多账户得后缀（`imap.gmail-1.com`）；文件夹名因此只是技术名，不是地址。
2. **文件夹优先级：** 先 `INBOX`，再 Sent 文件夹，再任意其他文件夹 – 这样满邮箱也能找到地址。
3. **读取窗口分级：** 从文件尾 256 KB → 8 MB → 整文件。巨大附件可能把最后的邮件分隔符推得很后；固定窗口否则会空手。
4. **Mbox 分隔符：** 以 `From ` 开头的行标记一封邮件的开始。**最后五封**邮件被使用。
5. **地址访问：** 每封邮件取 `To:`（收到）或 `From:`（发出）的第一个地址，按字符扫描（local-part 字符、`@`、域字符、域中要求点）– 刻意无 Regex 依赖。
6. **多数决：** 五封邮件中出现最频繁的地址获胜。理由：多收件人行中的*第一个*地址可能是分发列表或 noreply 账户（`Strata@noreply.github.com` 在测试中曾想欺骗我们）；自己的地址则在每封收到的邮件中。
7. **回退：** 无法确定时，Chip 中放文件夹名。导入仍运行 – 地址是显示，不是条件。

## 迁移到 Outlook 和其他程序

- **Outlook (.pst/.ost)：** 无明文件，直接文件读取不行。两条路：
  - **COM（Windows，Outlook 已安装）：** `Outlook.Application` 对象 → Namespace → `GetDefaultFolder`（Inbox / SentItems）→ `Items` → 最后命中；地址来自 `To:` 或 `SenderEmailAddress`。对五封邮件用同一多数决配方。
  - **Microsoft Graph（无 Outlook 安装）：** `mailFolders/inbox/messages?$top=5` 或 SentItems；评估 `toRecipients` / `from` 字段，同样投票。
- **其他基于 mbox 的程序：** 与 Thunderbird 配方相同（mbox 格式、`From ` 分隔符、分级窗口、多数决）。
- **无客户端的 IMAP 兼容服务器：** 按 IMAP 列文件夹，按 FETCH 取最后 5 封（BODY[HEADER.FIELDS (TO FROM)]) – 同样投票。

## 栏的 UI 行为（边打磨边记录）

- **Chip 宽度随名字而定**（`flex:0 0 auto`，上限 420 px，非常长的名字用省略号）。
- **换行：** `flex-wrap:wrap` – 达到窗口宽度时，下一行在**当前行下方**继续；不向右跑、不横向滚动。
- **点击逻辑：** 点 Chip 把视图限定到该账户；再点同一 Chip 又抬起（恢复全部）。
- **来源：** 来源标签（`✉ Thunderbird`）固定在 Chip 前的左侧；未来的来源（如 Outlook）各得自己下面的一条栏。