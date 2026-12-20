# Guide: Mail import (IMAP) and the question about Outlook/Thunderbird

As of 19 December 2026. **Status: built, but not tested here** – no real
test mailbox access was available. The import is deliberately only an
**option**, which must be activated explicitly and consciously by yourself.
This guide describes how that works, and records what is planned for the app.

## 1. Why an option and not a standard

Mails are private data. Athenaeum may not pull anything from the mailbox
that the user does not release themselves. Therefore:

- without a `[mail]` section in `athenaeum.toml` the import is **completely
  deactivated** (no button, no poll, no connection);
- the **password never sits in the config file**;
- only what the user consciously fetches (button) or what the activated
  background poll fetches is imported – both require `aktiv = true`.

## 2. Activate (consciously and explicitly)

1. Add the section in `athenaeum.toml` (on the Pi: `daten/athenaeum.toml`)
   – only uncritical schedule data:

   ```toml
   [mail]
   aktiv = true
   imap_server = "imap.example.org"   # of the provider, never foreign
   port = 993                          # 993 = TLS, 143 = STARTTLS
   sicher = "tls"                      # or "starttls"
   ordner = "INBOX"
   benutzer = "you@example.org"
   abstand_sekunden = 900              # background poll, minimum 60
   ```

2. Restart the service (`sudo systemctl restart athenaeum`).
3. **Password** – one of two sources, the environment variable wins:
   - `ATHENAEUM_MAIL_PASS` as environment variable; on the Pi cleanly as a
     separate file with rights `600` (e.g. `/etc/athenaeum/mail.pass` via
     `EnvironmentFile=` in the systemd unit), never in plaintext into the
     repo;
   - or the button **„Fetch mails"** in the interface: if the password is
     missing, a glass card with a password field asks for it and remembers
     it **only in RAM** of this server run. After a restart it is gone.
4. Press the button or wait: unread mails become documents (attachments per
   document, mail text as full text), the mails themselves remain where
   they are, marked as read. A merkliste (message ID) prevents double
   imports even after restarts.

## 3. Data-protection notes (important, also stated in the app)

- Mails leave your own infrastructure **only** on the way to your own Pi
  and (if configured) into your own pCloud backup target;
- no cloud import, no third-party upload; the config carries no secrets;
- whoever wants to import only certain folders sets `ordner` accordingly;
- only what is actively fetched is imported – the import deletes and
  moves **nothing** in the mailbox.

## 4. Outlook and Thunderbird: how do we get to the data?

**Our way is Thunderbird:** import and reading run over the local mbox
files of your own Thunderbird profile – **without accounts and without
passwords**, because Thunderbird already keeps the mailboxes synchronised
and has the data available as pure files. That fits the basic idea: own
data, own hardware, no foreign accounts in play.

**Outlook remains self-evidently possible** – the possibility exists and is
documented (below) – but is not installed on this machine and is therefore
not taken along. Short answer: **Thunderbird reads itself without a
password**, Outlook only with the help of the runtime environment.

### Thunderbird (present on this machine)

- The profile lies under
  `%APPDATA%\Thunderbird\Profiles\<profile>.default-release\`;
  the subfolder `ImapMail\<account>\` contains per account and folder
  **mbox files** (e.g. `INBOX`, `Sent`): pure text, attachments as MIME
  parts in the file. Here seven accounts lie (three Gmail-,
  three one.com-, one iCloud account) – checked on 19 December.
- **No password needed:** mbox is a plain file format; Thunderbird keeps
  the accounts synchronised, so the files are current. A client can read
  these files directly (parse MIME, extract attachments) and report them to
  your own Pi – without IMAP credentials at all.
- Details: as long as Thunderbird runs, it writes along – reading is robust
  (remember sizes/offsets), if needed pull a file copy; process large
  inboxes in portions.

### Outlook (not installed on this machine)

- **Classic Outlook:** data lies in `.ost`/`.pst`, not as text. Access
  without password via the **COM interface** (Outlook object model), as
  long as Outlook runs and is logged in; alternatively PST libraries for
  offline files.
- **New Outlook:** no local storage anymore (web-based); only via the Graph
  API with OAuth – that would be a conscious extra effort with cloud
  reference and would come closer to the basic idea („local sovereignty")
  than anything else.

### For the app (planned, not built)

- **Main source Thunderbird-mbox** (passwordless, local, without accounts)
  – the documented and desired way;
- **Outlook-COM** (only classic Outlook, only while it runs) remains
  available as a self-evident possibility, but is not installed here;
- **explicit opt-in per account and folder** in the app options, with a
  clear data-protection note: only locally read, user-released folders are
  transferred – and exclusively to your own Pi; no cloud, no third party;
  revocable and deletable at any time;
- the IMAP way remains as an alternative for servers without local clients.

## 5. Proven read test in your own TB profile (19 December)

With `examples/tbtest.rs` (read-only, no write access to the profile) the
own Thunderbird profile was read out:

    cargo run -p athenaeum-server --example tbtest
    cargo run -p athenaeum-server --example tbtest -- --extrahieren <folder>

Result on the own profile: **121 mails and 106 attachments** over seven
accounts/folders read (inter alia `imap.one.com/Sent` with transfers and
OpenPGP blocks as named attachments). The way „fetch mails and attachments
from Thunderbird, without accounts and passwords" is thus **proven**; the
handover to the Pi (app resp. helper) is the next step.

## 6. One button, two hands: „Fetch mails" in the web GUI and in the app

The button **„Fetch mails"** is deliberately a *single* job – whether in
the web GUI or (later) in the app. Who executes, the state decides:

0. **Order:** The button always fixes the job first; whether and who
   executes it, the state decides only afterwards. The job **waits in the
   queue** until a runner fetches it – even if you close the GUI first.
1. **Can the server itself (IMAP configuration plus password)?** Then it
   fetches the mails directly (section 2) – the status message names the
   numbers.
2. **Otherwise the job goes to a runner** – a machine with a Thunderbird
   profile (helper or later the app): the button sets the job on the
   server; the runner fetches it, reads the released mbox folders and
   returns attachments plus mail text to `/api/mail/uebernehmen`; the
   server pulls them in via the known ingest pipeline (structure, rules,
   AI suggestions like any other document).

Starting runners (on the machine with the TB profile):

    cargo run -p athenaeum-server --example tbtest -- --helper http://<pi>:8420
    # braked first run:
    cargo run -p athenaeum-server --example tbtest -- --helper http://<pi>:8420 --einmal --limit 2

The runner remembers per target a merkliste
(`%APPDATA%\Athenaeum\tbhelper\state-<target>.txt`), so nothing arrives
twice; written is exclusively there – never into the TB profile. The
web-GUI status line reports after the button press whether the server
itself fetched or the job was handed to a runner (including a note if no
runner is online yet). Imported mails additionally get their own
**mail bar under the header**: the mailboxes stand there as chips from
left to right; a click switches the entire view to this mailbox (the left
„All documents" lifts again, and a second click on the chip does too). The
chips show the **mail address** of the account (the helper determines it
from the newest INBOX mail of the account); where it is not determinable,
the account name stands. In the document list the imported mails carry the
chip „✉ Mail" with account and folder as a hint. If no runner is online
and IMAP is configured but without password, the GUI offers the password
as an **escape** – aborting still leaves the job in the queue.

**Data-protection note for both hands:** The runner transfers only the
locally read, consciously released folder contents – exclusively to your
own Pi; no cloud, no third parties; revocation and deletion possible at any
time (remove the folder from the merkliste resp. delete documents in the
GUI).

## 7. First test run (as soon as a mailbox is free)

1. Set `[mail]`, restart the service;
2. Button „Fetch mails", enter password in the dialog (RAM);
3. Read the status line: unread/taken over/skipped;
4. Check new documents (title = subject resp. attachment name, mails
   without subject carry the placeholder „(without subject)", full text =
   mail text), accept/reject suggestions as usual; the duplicate key stays
   the raw subject, so that two mails without subject on the same day do
   not stick together; nested Thunderbird subfolders pull along as
   `sub/folder` into the storage – every folder name is path-safely secured
   segment by segment, the structure of the client mirrors itself on the
   server;
5. Check the mailbox: mails stand as read, nothing is missing.

*This guide is deliberately honest: nothing here was tested against a real
mailbox. The code is built and the error paths checked (no password, no
server, wrong folder), the real run is still pending.*