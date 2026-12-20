# Determining mail addresses – recipe for rebuilds (Outlook & Co.)

The mail bar shows people addresses, not technical folder names
(`imap.gmail-2.com`). Where the address comes from and how the principle
transfers to other mail programs – recorded here.

## Basic idea

Your own address stands **in the mails themselves**, not in the account
configuration:

- **Incoming mails** name your own address in the `To:` field.
- **Sent mails** (Sent/Gesendet) name it in the `From:` field.
- Account configurations, by contrast, often contain aliases, display names
  or server shortcuts – fit for display that is rarely so.

## Thunderbird recipe (Athenaeum helper, `tbtest.rs`)

1. **Storage:** `Profile/ImapMail/<account>/…`. Several accounts on the same
   server get suffixes (`imap.gmail-1.com`); the folder name is therefore
   only a technical name, no address.
2. **Folder priority:** first `INBOX`, then Sent folders, then any other
   folders – so the address is found even with full inboxes.
3. **Staged read windows:** from the file end 256 KB → 8 MB → whole file.
   Huge attachments can push the last mail separator far to the back; a
   rigid window would otherwise come away empty.
4. **Mbox separators:** lines beginning with `From ` mark the start of a
   mail. The **last five** mails are used.
5. **Address access:** per mail the first address from `To:` (incoming) resp.
   `From:` (sent), searched by character walk (local-part characters, `@`,
   domain characters, dot in the domain required) – deliberately without a
   regex dependency.
6. **Majority vote:** wins the address that occurs most often among the five
   mails. Reason: the *first* address of a multi-recipient line can be a
   mailing list or a noreply account (`Strata@noreply.github.com` once tried
   to deceive us in the tests); your own address, by contrast, stands in
   every incoming mail.
7. **Fallback:** if nothing is determinable, the folder name stands in the
   chip. The import runs anyway – the address is display, no condition.

## Transfer to Outlook and other programs

- **Outlook (.pst/.ost):** no plaintext files, direct file reading does not
  work. Two paths:
  - **COM (Windows, Outlook installed):** `Outlook.Application` object →
    namespace → `GetDefaultFolder` (Inbox / SentItems) → `Items` →
    last hits; address from `To:` resp. `SenderEmailAddress`. Apply the same
    majority recipe over five mails.
  - **Microsoft Graph (without Outlook installation):**
    `mailFolders/inbox/messages?$top=5` resp. SentItems; evaluate fields
    `toRecipients` / `from`, vote the same way.
- **Other mbox-based programs:** identical to the Thunderbird recipe (mbox
  format, `From ` separators, staged windows, majority vote).
- **IMAP-capable servers without client:** list the folders via IMAP,
  last 5 mails via FETCH (BODY[HEADER.FIELDS (TO FROM)]) – same vote.

## UI behaviour of the bar (read along while filing)

- **Chip width follows the name** (`flex:0 0 auto`, upper limit 420 px,
  ellipsis at very long names).
- **Wrapping:** `flex-wrap:wrap` – when the window width is reached, the
  next row continues **below** the current one; nothing runs away to the
  right and nothing scrolls sideways.
- **Click logic:** a click on a chip limits the view to this account; a
  renewed click on the same chip lifts again.
- **Source:** the source label (`✉ Thunderbird`) sits fixed on the left in
  front of the chips; future sources (e.g. Outlook) each get their own bar
  below.