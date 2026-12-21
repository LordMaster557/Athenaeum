// Gemeinsames Wörterbuch fuer die Konfigurations-Seiten (Postfächer, Backup,
// Drucker/Scanner, Datenbank). Die Sprache kommt aus dem ?lang-Parameter
// (Rust haengt ihn an, Cookies sind zwischen WebView-Fenstern nicht immer
// geteilt), sonst aus dem Cookie, sonst Deutsch. T() liefert zur Laufzeit
// gebaute Textstellen; data-i18n die statischen.
// Feedback-Paket 1 (Token-Auth): Token aus ?token= uebernehmen, beim ersten
// Zugriff einmal fragen und beim Fetch als Header X-Athenaeum-Token mitsenden.
(function () {
  // In-Memory-Fallback: Chromium sperrt localStorage in Third-Party-iframe
// s (App-iframe gegenueber tauri.localhost). Das Token aus dem URL-Parameter
// bleibt damit auch dort nutzbar.
var athenaeumMemoToken = "";
function athenaeumTokenHolen() {
  try { const t = localStorage.getItem("athenaeum_token"); if (t) return t; } catch (e) {}
  return athenaeumMemoToken;
}
function athenaeumTokenLegen(t) {
  athenaeumMemoToken = t;
  try { localStorage.setItem("athenaeum_token", t); } catch (e) {}
}
function athenaeumCookieSetzen(t) {
  try { document.cookie = "athenaeum_token=" + t + "; path=/"; } catch (e) {}
}
const treffer = location.search.match(/[?&]token=([^&]+)/);
const sprach = location.search.match(/[?&]lang=([a-z]{2})/);
if (sprach) {
  // Sprache als Cookie mitlegen: die Sprach-Logik liest URL oder Cookie -
  // frueher verlor der replaceState-Schritt das ?lang vor der Logik.
  try { document.cookie = "athenaeum_sprache=" + sprach[1] + "; path=/; max-age=31536000"; } catch (e) {}
}
if (treffer || sprach) {
    try { if (treffer) { athenaeumTokenLegen(treffer[1]); athenaeumCookieSetzen(treffer[1]); } } catch (e) {}
    history.replaceState(null, "", location.pathname + (sprach ? "?lang=" + sprach[1] : ""));
  }
})();
(function () {
  const originalFetch = window.fetch.bind(window);
  window.fetch = function (input, init) {
    init = init || {};
    const headers = new Headers(init.headers || {});
    let token = "";
    try { token = athenaeumTokenHolen(); if (token) athenaeumCookieSetzen(token); } catch (e) {}
    if (token) headers.set("X-Athenaeum-Token", token);
    init.headers = headers;
    return originalFetch(input, init).then(function (res) {
      if (res.status === 401 && !sessionStorage.getItem("athenaeum_token_gefragt")) {
        sessionStorage.setItem("athenaeum_token_gefragt", "1");
        const eingegeben = prompt("Athenaeum-Token (steht in der Server-Config, api_token):");
        if (eingegeben) {
          try { athenaeumTokenLegen(eingegeben.trim()); athenaeumCookieSetzen(eingegeben.trim()); } catch (e) {}
          sessionStorage.removeItem("athenaeum_token_gefragt");
          return window.fetch(input, init);
        }
      }
      return res;
    });
  };
})();
const CONFIG_I18N = {
  de: {
    mail_titel: "Postfächer",
    mail_hinweis: "Zwei Wege zu neuen Mails: der Thunderbird-Runner liest die Profile des Rechners (Konten tauchen automatisch auf), und externe IMAP-Postfächer ruft der Server selbst ab – ohne Runner.",
    mail_konten_karte: "Bekannte Konten (Runner-Meldung)",
    mail_sp_konto: "Konto", mail_sp_adresse: "Adresse", mail_sp_ordner: "Ordner gemeldet",
    mail_abrufen: "Jetzt Mails abrufen", mail_neu_laden: "Liste neu laden",
    mail_neu_karte: "Neues Mailpostfach (externes IMAP, Server-Abruf)",
    mail_warnung: "<b>Bitte beachten:</b> Mit einem externen IMAP-Postfach lädt Athenaeum Daten <b>von außen</b> in deine Bibliothek. Damit hast du Kontakt ins WAN und zu anderen Diensten, Konten und Mailern – der Rest des Systems (Thunderbird-Runner, Scanner, Vorschauen) bleibt bewusst lokal. Überlege dir bewusst, ob du dieses Postfach hier anbindest.<br><br><b>Sicherheitshinweis:</b> Das Passwort liegt in der Datei <code>athenaeum-lokal.toml</code> im <b>Klartext</b> auf dem Server. Das ist ein Sicherheitsproblem: bei fremdem Zugriff auf den Server (bösartige Dritte, Schadprogramme, verlorene Backups) könnten dieses und weitere Konten missbraucht werden. Nutze daher nach Möglichkeit App-Passwörter oder eigene, zweckgebundene Konten – und halte den Server zugriffsgeschützt.",
    mail_name: "Name (Anzeige)", mail_name_ph: "z. B. Arbeitspostfach",
    mail_server: "IMAP-Server", mail_benutzer: "Benutzer", mail_ordner: "Ordner",
    mail_passwort: "Passwort (leer lassen = Konto bleibt aus)",
    mail_empfehlung: "Empfehlung: möglichst komplex, ab 8 Zeichen mit Sonderzeichen, Zahlen und Groß-/Kleinschreibung (max. 64 Zeichen). Umlaute und Sonderzeichen sind unterstützt. Aufbewahrung am besten im Passwortmanager – nie im Klartext am Schreibtisch.",
    mail_aktiv: "Abruf aktiv", mail_speichern: "Postfach speichern",
    mail_hinterlegt_karte: "Hinterlegte IMAP-Postfächer",
    mail_sp_name: "Name", mail_sp_server: "Server", mail_sp_benutzer: "Benutzer",
    mail_sp_aktiv: "Aktiv", mail_sp_passwort: "Passwort",
    mail_anlegen_karte: "Neues Postfach anlegen – Thunderbird oder Outlook",
    mail_tb: "<b>Thunderbird – danach läuft alles automatisch:</b> Öffne Thunderbird einmalig und lege das Postfach dort an (Menü → „Konto hinzufügen“, Adresse und Passwort eingeben; Thunderbird verbindet das Postfach selbst). Athenaeum übernimmt ab da selbst: beim nächsten Lauf werden <b>alle</b> Mailkästen aus Thunderbird automatisch erkannt, gelesen und hier sowie in der Mails-Leiste angezeigt. Du musst in Athenaeum danach nichts einrichten, verbinden oder testen.",
    mail_outlook: "<b>Outlook – aktuell noch nicht automatisch:</b> Outlook legt Mails in eigene Datei-Postfächer (PST/OST), die Athenaeum derzeit nicht lesen kann. Zwei Wege stehen dir offen: das IMAP-Formular weiter oben verwenden (Server-Abruf, bitte den Hinweis dort beachten) – oder warten, bis der Outlook-Leser als eigene Ausbaustufe dazukommt.",
    mail_kein: "<b>Überhaupt kein Mail-Programm?</b> Dann füll das IMAP-Formular oben aus; der Server ruft das Postfach dann ganz allein ab.",
    mail_keine_konten: "Noch keine Konten gemeldet – Runner-Lauf ausführen.",
    mail_keine_imap: "Noch keine externen IMAP-Postfächer hinterlegt.",
    mail_ja: "ja", mail_nein: "nein", mail_gesetzt: "gesetzt", mail_loeschen: "Löschen",
    mail_queue: "Auftrag liegt in der Queue – der Runner zieht gleich.",
    mail_gespeichert_imap: "Postfach gespeichert – Abruf läuft warm.",
    mail_keine_antwort: "Keine Antwort vom Server.",
    bk_titel: "Backup & Wiederherstellung",
    bk_hinweis: "Der Sicherungs-Job auf deinem Rechner holt die Daten vom Server und spiegelt sie an das gewählte Ziel. Diese Maske stellt den Zeitplan, das Ziel, die Aufbewahrung und die Verschlüsselung ein; der Job liest dieselben Werte.",
    bk_zeit_karte: "Zeitplan und Ziel",
    bk_zeit_label: "Tägliche Sicherung um (HH:MM)",
    bk_anmeldung: "Zusätzlich bei Anmeldung am Rechner",
    bk_ziel_label: "Ziel-Pfad für die Sicherungen",
    bk_anzahl_label: "Anzahl der vorgehaltenen Sicherungen (1–99)",
    bk_speichern: "Backup-Einstellungen speichern",
    bk_verschluesselung_karte: "Verschlüsselung",
    bk_warnung: "<b>Bitte beachten:</b> Verschlüsselte Sicherungen schützen deine Daten vor fremden Blicken am Zielort. Das Passwort wird beim ersten Sicherungslauf auf dem Sicherungs-Rechner in den DPAPI-Anmeldespeicher übernommen; danach kann dieses Feld leer bleiben. Solange hier noch ein Passwort steht, liegt es auf dem Server im Klartext – ein Sicherheitsrisiko bei fremdem Zugriff. Nutze ein eigenes, zweckgebundenes Passwort (Passwortmanager!) und leere das Feld nach der ersten Migration. Ohne Verschlüsselung ruht die Sicherung unverschlüsselt am Ziel.<br><br><b>Aufbewahrung:</b> Beim ersten Sicherungslauf auf diesem Rechner wird das Passwort in den DPAPI-Anmeldespeicher übernommen (pro Windows-Benutzer verschlüsselt, nur dort enthüllbar); danach kann das Feld auf dem Server leer bleiben – der Sicherungslauf holt es dann aus dem Anmeldespeicher.",
    bk_verschluesseln: "Sicherungen verschlüsseln",
    bk_passwort: "Passwort für die Verschlüsselung",
    bk_empfehlung: "Empfehlung: möglichst komplex, ab 8 Zeichen mit Sonderzeichen, Zahlen und Groß-/Kleinschreibung (max. 64 Zeichen). Umlaute und Sonderzeichen sind unterstützt. Aufbewahrung am besten im Passwortmanager – ohne dieses Passwort ist die Sicherung später nicht zu öffnen.",
    bk_wiederherstellung_karte: "Wiederherstellung – die logische Kette",
    bk_schritt1: "<b>Sicherung wählen:</b> im Ziel-Ordner die gewünschte Sicherung aussuchen (die ältesten fallen mit der Aufbewahrungszahl von selbst weg).",
    bk_schritt2: "<b>Prüfen:</b> der Sicherungs-Job prüft den Hash-Wert der Datei, bevor er anfässt – eine beschädigte Sicherung wird abgelehnt, nicht installiert.",
    bk_schritt3: "<b>Erst an ein Test-Ziel:</b> die Wiederherstellung entpackt an einen freien Ort (z. B. einen Test-Ordner), nie sofort über die lebende Bibliothek.",
    bk_schritt4: "<b>Gegenprüfen:</b> der Integritäts-Check (<code>/api/integritaet</code>) vergleicht die wiederhergestellten Dateien mit den Hash-Werten der Datenbank.",
    bk_schritt5: "<b>Übernehmen:</b> erst wenn prüft und gegengeprüft sind, wird die Test-Ablage gegen die lebende Bibliothek getauscht – ein Schritt, der bewusst bestätigt wird.",
    bk_kette_hinweis: "Die Knöpfe für diese Kette (Sicherung auflisten, prüfen, wiederherstellen) folgen mit dem Sicherungs-Job als eigener Ausbauschritt; die Einstellungen hier laufen schon.",
    bk_standard: "Standard: P:\\Athenaeum_Backup (pCloud-Mount)",
    bk_passwort_setzt: "ist gesetzt – zum Ändern neu eintragen",
    drucker_titel: "Drucker / Scanner",
    drucker_hinweis: "Treiberlos per eSCL-Pull: der Server zieht vom Drucker. Deine Einstellungen gelten sofort; Athenaeum überschreibt damit die bestehende Konfiguration und speichert sie in der Datei <code>athenaeum-lokal.toml</code> im Datenordner des Servers. Anleitung unter Hilfe → Dokus.",
    drucker_aktiv: "Scanner aktiv",
    drucker_uri: "Geräte-URI (suchen oder via <code>scanimage -L</code> auf dem Server ermitteln)",
    drucker_suchen: "Geräte suchen",
    drucker_quelle: "Quelle (Voreinstellung; pro Aufruf wählbar)",
    drucker_format: "Format",
    drucker_aufloesung: "Auflösung in dpi (75–1200)",
    drucker_speichern: "Speichern",
    drucker_testen: "Testlauf (ein Blatt)",
    drucker_gespeichert: "Gespeichert und übernommen.",
    drucker_keine_antwort: "Keine Antwort vom Server.",
    drucker_suche_laeuft: "Suche Geräte…",
    drucker_adresse: "Adresse: ",
    drucker_klick: "Klick übernimmt die Adresse",
    drucker_keine_geraete: "Keine Geräte gefunden – läuft der Drucker im Netz?",
    drucker_uebernommen: "Adresse übernommen – jetzt speichern.",
    drucker_gefunden: " Gerät(e) gefunden – Klick auf eine Karte übernimmt die Adresse.",
    drucker_nichts: "Nichts gefunden.",
    drucker_test_laeuft: "Testlauf… ein Blatt kann dauern.",
    db_titel: "Datenbank & Speicherorte",
    db_hinweis: "Wo Athenaeum seine Schätze ablegt: Datenbank-Ordner, Dokumenten-Bibliothek und Mail-Ablage. Änderungen greifen beim nächsten Server-Start – die Migrationen ordnen die Dateien dann von selbst um. Über „Server-Ordner wählen…“ lässt sich der <b>Server-</b>Ordnerbaum klickbar durchsuchen: Die Pfade liegen auf dem Server, nicht auf diesem Rechner – deshalb zeigt diese Seite den Server-Baum und keinen nativen Dialog (der würde die falsche Maschine browsen).",
    db_daten_label: "Daten-Ordner (Datenbank, Archiv, Konfiguration)",
    db_bib_label: "Speicherort der Dokumente (Bibliothek)",
    db_mail_label: "Speicherort der Mails (Mail-Ablage)",
    db_waehle: "Server-Ordner wählen…",
    db_leer: "leer = Standard",
    db_speichern: "Pfade speichern",
    db_up: "…eine Ebene höher",
    db_uebernehmen: "Diesen Ordner übernehmen",
    db_zu: "Auswahl schließen",
    db_standard: "Standard: ",
    db_ordner: "Ordner: ",
    db_keine_unter: "Keine Unterordner.",
    db_uebernommen_status: "Ordner übernommen – jetzt speichern.",
    db_gespeichert: "Gespeichert.",
  },
  en: {
    mail_titel: "Mailboxes",
    mail_hinweis: "Two ways to new mails: the Thunderbird runner reads the machine's profiles (accounts appear automatically), and external IMAP mailboxes are fetched by the server itself – without a runner.",
    mail_konten_karte: "Known accounts (runner report)",
    mail_sp_konto: "Account", mail_sp_adresse: "Address", mail_sp_ordner: "Folders reported",
    mail_abrufen: "Fetch mails now", mail_neu_laden: "Reload list",
    mail_neu_karte: "New mailbox (external IMAP, server fetch)",
    mail_warnung: "<b>Please note:</b> With an external IMAP mailbox, Athenaeum loads data <b>from outside</b> into your library. That gives you contact to the WAN and to other services, accounts and mailers – the rest of the system (Thunderbird runner, scanner, previews) stays deliberately local. Decide consciously whether you bind this mailbox here.<br><br><b>Security note:</b> The password sits in the file <code>athenaeum-lokal.toml</code> in <b>plaintext</b> on the server. That is a security problem: with foreign access to the server (malicious third parties, malware, lost backups) this and further accounts could be misused. Prefer app passwords or your own dedicated accounts – and keep the server access-protected.",
    mail_name: "Name (display)", mail_name_ph: "e.g. work mailbox",
    mail_server: "IMAP server", mail_benutzer: "User", mail_ordner: "Folder",
    mail_passwort: "Password (leave empty = account stays off)",
    mail_empfehlung: "Recommendation: as complex as possible, at least 8 characters with special characters, digits and upper/lower case (max. 64). Umlauts and special characters are supported. Keep it in the password manager – never in plaintext on the desk.",
    mail_aktiv: "Fetch active", mail_speichern: "Save mailbox",
    mail_hinterlegt_karte: "Stored IMAP mailboxes",
    mail_sp_name: "Name", mail_sp_server: "Server", mail_sp_benutzer: "User",
    mail_sp_aktiv: "Active", mail_sp_passwort: "Password",
    mail_anlegen_karte: "Create a new mailbox – Thunderbird or Outlook",
    mail_tb: "<b>Thunderbird – after that everything runs automatically:</b> Open Thunderbird once and create the mailbox there (menu → “Add account”, enter address and password; Thunderbird connects the mailbox itself). From then on Athenaeum takes over: on the next run <b>all</b> mailboxes from Thunderbird are recognised automatically, read and shown here and in the mail bar. You do not have to set up, connect or test anything in Athenaeum afterwards.",
    mail_outlook: "<b>Outlook – not automatic yet:</b> Outlook keeps mails in its own file mailboxes (PST/OST), which Athenaeum cannot read currently. Two paths are open: use the IMAP form above (server fetch, please note the warning there) – or wait until the Outlook reader arrives as its own extension.",
    mail_kein: "<b>No mail program at all?</b> Then fill in the IMAP form above; the server fetches the mailbox entirely on its own.",
    mail_keine_konten: "No accounts reported yet – run the runner.",
    mail_keine_imap: "No external IMAP mailboxes stored yet.",
    mail_ja: "yes", mail_nein: "no", mail_gesetzt: "set", mail_loeschen: "Delete",
    mail_queue: "Job is in the queue – the runner will pick it up.",
    mail_gespeichert_imap: "Mailbox saved – fetching is warming up.",
    mail_keine_antwort: "No answer from the server.",
    bk_titel: "Backup & Restore",
    bk_hinweis: "The backup job on your machine fetches the data from the server and mirrors it to the chosen target. This mask sets schedule, target, retention and encryption; the job reads the same values.",
    bk_zeit_karte: "Schedule and target",
    bk_zeit_label: "Daily backup at (HH:MM)",
    bk_anmeldung: "Additionally at logon on this machine",
    bk_ziel_label: "Target path for the backups",
    bk_anzahl_label: "Number of kept backups (1–99)",
    bk_speichern: "Save backup settings",
    bk_verschluesselung_karte: "Encryption",
    bk_warnung: "<b>Please note:</b> Encrypted backups protect your data from foreign eyes at the target. The password is taken into the DPAPI credential store on the backup machine at the first run; afterwards this field may stay empty. As long as a password sits here, it lies in plaintext on the server – a security risk with foreign access. Use your own dedicated password (password manager!) and empty the field after the first migration. Without encryption the backup rests unencrypted at the target.<br><br><b>Retention:</b> At the first backup run on this machine the password moves into the DPAPI credential store (encrypted per Windows user, decryptable only there); afterwards the field on the server may stay empty – the backup run fetches it from the credential store then.",
    bk_verschluesseln: "Encrypt backups",
    bk_passwort: "Password for the encryption",
    bk_empfehlung: "Recommendation: as complex as possible, at least 8 characters with special characters, digits and upper/lower case (max. 64). Umlauts and special characters are supported. Keep it in the password manager – without this password the backup cannot be opened later.",
    bk_wiederherstellung_karte: "Restore – the logical chain",
    bk_schritt1: "<b>Choose backup:</b> pick the wanted backup in the target folder (the oldest fall away with the retention count by themselves).",
    bk_schritt2: "<b>Verify:</b> the backup job checks the file's hash before it touches anything – a damaged backup is rejected, not installed.",
    bk_schritt3: "<b>First to a test target:</b> the restore unpacks to a free place (e.g. a test folder), never straight over the living library.",
    bk_schritt4: "<b>Counter-check:</b> the integrity check (<code>/api/integritaet</code>) compares the restored files with the hash values of the database.",
    bk_schritt5: "<b>Adopt:</b> only when verified and counter-checked is the test staging swapped against the living library – a step that is consciously confirmed.",
    bk_kette_hinweis: "The buttons for this chain (list backups, verify, restore) follow with the backup job as its own extension; the settings here already run.",
    bk_standard: "Default: P:\\Athenaeum_Backup (pCloud mount)",
    bk_passwort_setzt: "is set – enter anew to change",
    drucker_titel: "Printer / Scanner",
    drucker_hinweis: "Driverless per eSCL pull: the server pulls from the printer. Your settings take effect immediately; Athenaeum thereby overwrites the existing configuration and stores it in the file <code>athenaeum-lokal.toml</code> in the server's data folder. Guide under Help → Docs.",
    drucker_aktiv: "Scanner active",
    drucker_uri: "Device URI (search or determine via <code>scanimage -L</code> on the server)",
    drucker_suchen: "Search devices",
    drucker_quelle: "Source (default; selectable per call)",
    drucker_format: "Format",
    drucker_aufloesung: "Resolution in dpi (75–1200)",
    drucker_speichern: "Save",
    drucker_testen: "Test run (one sheet)",
    drucker_gespeichert: "Saved and adopted.",
    drucker_keine_antwort: "No answer from the server.",
    drucker_suche_laeuft: "Searching devices…",
    drucker_adresse: "Address: ",
    drucker_klick: "Click adopts the address",
    drucker_keine_geraete: "No devices found – is the printer on the network?",
    drucker_uebernommen: "Address adopted – now save.",
    drucker_gefunden: " device(s) found – click on a card adopts the address.",
    drucker_nichts: "Nothing found.",
    drucker_test_laeuft: "Test run… a sheet can take time.",
    db_titel: "Database & storage locations",
    db_hinweis: "Where Athenaeum puts its treasures: data folder, document library and mail storage. Changes take effect at the next server start – the migrations then reorder the files by themselves. Via „Choose server folder…“ you can browse the <b>server</b> folder tree clickably: the paths lie on the server, not on this machine – that is why this page shows the server tree and no native dialog (which would browse the wrong machine).",
    db_daten_label: "Data folder (database, archive, configuration)",
    db_bib_label: "Storage location of the documents (library)",
    db_mail_label: "Storage location of the mails (mail storage)",
    db_waehle: "Choose server folder…",
    db_leer: "empty = default",
    db_speichern: "Save paths",
    db_up: "…one level up",
    db_uebernehmen: "Adopt this folder",
    db_zu: "Close selection",
    db_standard: "Default: ",
    db_ordner: "Folder: ",
    db_keine_unter: "No subfolders.",
    db_uebernommen_status: "Folder adopted – now save.",
    db_gespeichert: "Saved.",
  },
  zh: {
    mail_titel: "邮箱",
    mail_hinweis: "两条新邮件之路：Thunderbird 运行器读取本机配置（账号自动出现），外部 IMAP 邮箱由服务器自行收取 – 无需运行器。",
    mail_konten_karte: "已知账号（运行器上报）",
    mail_sp_konto: "账号", mail_sp_adresse: "地址", mail_sp_ordner: "上报文件夹",
    mail_abrufen: "立即收取邮件", mail_neu_laden: "重新加载列表",
    mail_neu_karte: "新邮箱（外部 IMAP，服务器收取）",
    mail_warnung: "<b>请注意：</b>通过外部 IMAP 邮箱，Athenaeum 会从<b>外部</b>向你的库加载数据。由此你与 WAN 及其他服务、账号和邮件客户端接触 – 系统其余部分（Thunderbird 运行器、扫描仪、预览）刻意保持本地。请慎重决定是否在此绑定该邮箱。<br><br><b>安全提示：</b>密码以<b>明文</b>保存在服务器文件 <code>athenaeum-lokal.toml</code> 中。这是一个安全问题：他人访问服务器（恶意第三方、恶意软件、丢失的备份）可能滥用此及更多账号。请尽量使用应用密码或专用的独立账号 – 并保持服务器访问受保护。",
    mail_name: "名称（显示）", mail_name_ph: "例如 工作邮箱",
    mail_server: "IMAP 服务器", mail_benutzer: "用户", mail_ordner: "文件夹",
    mail_passwort: "密码（留空 = 账号保持关闭）",
    mail_empfehlung: "建议：尽可能复杂，至少 8 个字符，含特殊字符、数字和大小写（最多 64）。支持变音符号和特殊字符。最好保存在密码管理器中 – 绝不以明文放在桌上。",
    mail_aktiv: "收取启用", mail_speichern: "保存邮箱",
    mail_hinterlegt_karte: "已保存的 IMAP 邮箱",
    mail_sp_name: "名称", mail_sp_server: "服务器", mail_sp_benutzer: "用户",
    mail_sp_aktiv: "启用", mail_sp_passwort: "密码",
    mail_anlegen_karte: "新建邮箱 – Thunderbird 或 Outlook",
    mail_tb: "<b>Thunderbird – 之后一切自动运行：</b>打开 Thunderbird 一次并在那里创建邮箱（菜单 → “添加账户”，输入地址和密码；Thunderbird 自行连接邮箱）。此后 Athenaeum 自行接管：下一次运行时<b>所有</b> Thunderbird 邮箱都会被自动识别、读取并显示在此及邮件栏中。你此后无需在 Athenaeum 中设置、连接或测试任何内容。",
    mail_outlook: "<b>Outlook – 目前尚不自动：</b>Outlook 将邮件保存在自己的文件邮箱（PST/OST）中，Athenaeum 目前无法读取。两条路可选：使用上面的 IMAP 表单（服务器收取，请注意那里的提示）– 或等待 Outlook 读取器作为独立扩展加入。",
    mail_kein: "<b>根本没有邮件程序？</b>那么填写上面的 IMAP 表单；服务器将完全独自收取该邮箱。",
    mail_keine_konten: "尚未上报账号 – 请运行运行器。",
    mail_keine_imap: "尚未保存外部 IMAP 邮箱。",
    mail_ja: "是", mail_nein: "否", mail_gesetzt: "已设置", mail_loeschen: "删除",
    mail_queue: "任务在队列中 – 运行器马上会取走。",
    mail_gespeichert_imap: "邮箱已保存 – 收取正在预热。",
    mail_keine_antwort: "服务器无应答。",
    bk_titel: "备份与恢复",
    bk_hinweis: "备份任务在你的机器上从服务器取数据并镜像到所选目标。此界面设置时间表、目标、保留和加密；任务读取相同值。",
    bk_zeit_karte: "时间表与目标",
    bk_zeit_label: "每日备份时间（HH:MM）",
    bk_anmeldung: "另外在本机登录时",
    bk_ziel_label: "备份目标路径",
    bk_anzahl_label: "保留备份数量（1–99）",
    bk_speichern: "保存备份设置",
    bk_verschluesselung_karte: "加密",
    bk_warnung: "<b>请注意：</b>加密备份在目标处保护你的数据免受外人目光。密码在备份机器首次运行时进入 DPAPI 凭据存储；之后此字段可留空。只要这里还有密码，它就明文躺在服务器上 – 他人访问时是安全风险。请使用自己的专用密码（密码管理器！）并在首次迁移后清空该字段。无加密时备份以未加密形式停在目标地。<br><br><b>保留：</b>本机首次备份运行时密码进入 DPAPI 凭据存储（按 Windows 用户加密，仅该处可解密）；之后服务器上的字段可留空 – 备份运行随后从凭据存储取它。",
    bk_verschluesseln: "加密备份",
    bk_passwort: "加密密码",
    bk_empfehlung: "建议：尽可能复杂，至少 8 个字符，含特殊字符、数字和大小写（最多 64）。支持变音符号和特殊字符。最好保存在密码管理器中 – 没有此密码备份之后无法打开。",
    bk_wiederherstellung_karte: "恢复 – 逻辑链",
    bk_schritt1: "<b>选择备份：</b>在目标文件夹中挑选所需备份（最旧的随保留数自行脱落）。",
    bk_schritt2: "<b>校验：</b>备份任务在动手前检查文件哈希值 – 损坏的备份被拒绝，而非安装。",
    bk_schritt3: "<b>先到测试目标：</b>恢复解包到空闲位置（如测试文件夹），绝不直接覆盖活库。",
    bk_schritt4: "<b>反校验：</b>完整性检查（<code>/api/integritaet</code>）将恢复文件与数据库哈希值比较。",
    bk_schritt5: "<b>采纳：</b>只有在校验和反校验完成后，测试暂存才与活库交换 – 此步骤会被确认。",
    bk_kette_hinweis: "此链的按钮（列出备份、校验、恢复）随备份任务作为独立扩展加入；此处的设置已在运行。",
    bk_standard: "默认：P:\\Athenaeum_Backup（pCloud 挂载）",
    bk_passwort_setzt: "已设置 – 更改请重新输入",
    drucker_titel: "打印机 / 扫描仪",
    drucker_hinweis: "无驱动，通过 eSCL 拉取：服务器从打印机拉取。你的设置立即生效；Athenaeum 由此覆盖现有配置并保存到服务器数据文件夹中的文件 <code>athenaeum-lokal.toml</code>。指南见 帮助 → 文档。",
    drucker_aktiv: "扫描仪启用",
    drucker_uri: "设备 URI（搜索或在服务器上通过 <code>scanimage -L</code> 确定）",
    drucker_suchen: "搜索设备",
    drucker_quelle: "来源（默认；每次调用可选）",
    drucker_format: "格式",
    drucker_aufloesung: "分辨率 dpi（75–1200）",
    drucker_speichern: "保存",
    drucker_testen: "测试运行（一张）",
    drucker_gespeichert: "已保存并采用。",
    drucker_keine_antwort: "服务器无应答。",
    drucker_suche_laeuft: "正在搜索设备…",
    drucker_adresse: "地址：",
    drucker_klick: "点击采用地址",
    drucker_keine_geraete: "未找到设备 – 打印机在网络上吗？",
    drucker_uebernommen: "地址已采用 – 现在保存。",
    drucker_gefunden: " 个设备 – 点击卡片采用地址。",
    drucker_nichts: "未找到任何内容。",
    drucker_test_laeuft: "测试运行…一张可能需要时间。",
    db_titel: "数据库与存储位置",
    db_hinweis: "Athenaeum 把宝藏放在哪里：数据文件夹、文档库和邮件存储。更改在下次服务器启动时生效 – 迁移随后自行重排文件。通过“选择服务器文件夹…”可以可点击地浏览<b>服务器</b>文件夹树：路径在服务器上，不在这台机器上 – 因此本页显示服务器树而非原生对话框（那会浏览错误的机器）。",
    db_daten_label: "数据文件夹（数据库、归档、配置）",
    db_bib_label: "文档存储位置（库）",
    db_mail_label: "邮件存储位置（邮件存储）",
    db_waehle: "选择服务器文件夹…",
    db_leer: "空 = 默认",
    db_speichern: "保存路径",
    db_up: "…上一层",
    db_uebernehmen: "采用此文件夹",
    db_zu: "关闭选择",
    db_standard: "默认：",
    db_ordner: "文件夹：",
    db_keine_unter: "无子文件夹。",
    db_uebernommen_status: "文件夹已采用 – 现在保存。",
    db_gespeichert: "已保存。",
  },
  ja: {
    mail_titel: "メールボックス",
    mail_hinweis: "新しいメールへの二つの道：Thunderbird ランナーがマシンのプロファイルを読み（アカウントは自動で現れ）、外部 IMAP メールボックスはサーバー自身が取得 – ランナー不要。",
    mail_konten_karte: "既知のアカウント（ランナー報告）",
    mail_sp_konto: "アカウント", mail_sp_adresse: "アドレス", mail_sp_ordner: "報告フォルダ",
    mail_abrufen: "今すぐメールを受信", mail_neu_laden: "一覧を再読み込み",
    mail_neu_karte: "新しいメールボックス（外部 IMAP、サーバー取得）",
    mail_warnung: "<b>ご注意：</b>外部 IMAP メールボックスにより、Athenaeum はデータを<b>外部から</b>ライブラリへ読み込みます。由此 WAN および他のサービス、アカウント、メーラーとの接触が生じます – システムの残部（Thunderbird ランナー、スキャナ、プレビュー）は意図的にローカルのままです。このメールボックスをここで紐付けるかを慎重に判断してください。<br><br><b>セキュリティ注意：</b>パスワードはファイル <code>athenaeum-lokal.toml</code> に<b>平文</b>でサーバー上に置かれます。これはセキュリティ問題です：サーバーへの他人アクセス（悪意ある第三者、マルウェア、失われたバックアップ）でこのおよび他のアカウントが悪用され得ます。可能ならアプリパスワードまたは専用の独立アカウントを使い – サーバーへのアクセスを保護してください。",
    mail_name: "名前（表示）", mail_name_ph: "例：仕事用メールボックス",
    mail_server: "IMAP サーバー", mail_benutzer: "ユーザー", mail_ordner: "フォルダ",
    mail_passwort: "パスワード（空 = アカウントはオフのまま）",
    mail_empfehlung: "推奨：できるだけ複雑に、8 文字以上、特殊文字・数字・大文字小文字を含む（最大 64）。ウムラウトと特殊文字はサポート。パスワードマネージャーに保管 – 机上の平文には絶対に置かない。",
    mail_aktiv: "取得有効", mail_speichern: "メールボックスを保存",
    mail_hinterlegt_karte: "保存済みの IMAP メールボックス",
    mail_sp_name: "名前", mail_sp_server: "サーバー", mail_sp_benutzer: "ユーザー",
    mail_sp_aktiv: "有効", mail_sp_passwort: "パスワード",
    mail_anlegen_karte: "新しいメールボックスを作成 – Thunderbird または Outlook",
    mail_tb: "<b>Thunderbird – その後すべて自動で動きます：</b>Thunderbird を一度開きそこでメールボックスを作成（メニュー → 「アカウントを追加」、アドレスとパスワードを入力；Thunderbird が自身で接続）。以降 Athenaeum が自身で引き継ぎます：次の実行で<b>すべての</b> Thunderbird メールボックスが自動認識され、読み取られ、ここおよびメールバーに表示されます。その後 Athenaeum で何かを設定・接続・テストする必要はありません。",
    mail_outlook: "<b>Outlook – 現状まだ自動ではありません：</b>Outlook はメールを独自のファイルメールボックス（PST/OST）に置き、Athenaeum は現在読めません。二つの道：上の IMAP フォームを使う（サーバー取得、そこの注意を読みなさい）– または Outlook リーダーが独立拡張として加入するまで待つ。",
    mail_kein: "<b>メーラーが全くない？</b>上の IMAP フォームを埋めてください；サーバーがメールボックスを単独で取得します。",
    mail_keine_konten: "まだアカウントが報告されていません – ランナーを実行。",
    mail_keine_imap: "まだ外部 IMAP メールボックスが保存されていません。",
    mail_ja: "はい", mail_nein: "いいえ", mail_gesetzt: "設定済み", mail_loeschen: "削除",
    mail_queue: "ジョブはキューに – ランナーがすぐ引き取ります。",
    mail_gespeichert_imap: "メールボックス保存済み – 取得が温まっています。",
    mail_keine_antwort: "サーバーから応答なし。",
    bk_titel: "バックアップと復元",
    bk_hinweis: "バックアップジョブはマシン上でサーバーからデータを取り選んだ目標へミラーします。このマスクはスケジュール・目標・保持・暗号化を設定；ジョブは同じ値を読みます。",
    bk_zeit_karte: "スケジュールと目標",
    bk_zeit_label: "毎日のバックアップ時刻（HH:MM）",
    bk_anmeldung: "加えてこのマシンへのログオン時",
    bk_ziel_label: "バックアップの目標パス",
    bk_anzahl_label: "保持するバックアップ数（1–99）",
    bk_speichern: "バックアップ設定を保存",
    bk_verschluesselung_karte: "暗号化",
    bk_warnung: "<b>ご注意：</b>暗号化バックアップは目標地でデータを他人の目から守ります。パスワードはバックアップマシンでの初回実行時に DPAPI 認証情報ストアへ移ります；以降この欄は空のままでも可。ここにパスワードがある間、それはサーバー上に平文で置かれます – 他人アクセス時のセキュリティリスクです。自分の専用のパスワード（パスワードマネージャー！）を使い、初回移行後にこの欄を空にしてください。暗号化なしではバックアップは暗号化されずに目標地に残ります。<br><br><b>保持：</b>このマシンでの初回バックアップ実行時にパスワードは DPAPI 認証情報ストアへ移ります（Windows ユーザーごとに暗号化、その地でのみ復号可）；以降サーバー上の欄は空のまま可 – バックアップ実行がその後認証情報ストアから取ります。",
    bk_verschluesseln: "バックアップを暗号化",
    bk_passwort: "暗号化パスワード",
    bk_empfehlung: "推奨：できるだけ複雑に、8 文字以上、特殊文字・数字・大文字小文字を含む（最大 64）。ウムラウトと特殊文字はサポート。パスワードマネージャーに保管 – このパスワードがなければ後でバックアップを開けません。",
    bk_wiederherstellung_karte: "復元 – 論理の連鎖",
    bk_schritt1: "<b>バックアップを選択：</b>目標フォルダで欲しいバックアップを選ぶ（最古のは保持数に伴い自然に落ちる）。",
    bk_schritt2: "<b>検証：</b>バックアップジョブは手を付ける前にファイルのハッシュ値を検査 – 破損バックアップは拒否され、インストールされない。",
    bk_schritt3: "<b>まずテスト目標へ：</b>復元は空き地（例：テストフォルダ）へ解包し、生きたライブラリへ即座に重ねることはない。",
    bk_schritt4: "<b>反検証：</b>整合性チェック（<code>/api/integritaet</code>）は復元ファイルとデータベースのハッシュ値を比較。",
    bk_schritt5: "<b>採用：</b>検証と反検証が終わって初めてテスト用ステージングが生きたライブラリと交換される – このステップは意識的に確認される。",
    bk_kette_hinweis: "この連鎖のボタン（バックアップ一覧・検証・復元）はバックアップジョブとともに独立拡張として加入；ここの設定はすでに動いている。",
    bk_standard: "既定：P:\\Athenaeum_Backup（pCloud マウント）",
    bk_passwort_setzt: "設定済み – 変更には再入力",
    drucker_titel: "プリンター / スキャナー",
    drucker_hinweis: "ドライバーなし、eSCL でプル：サーバーがプリンターからプルします。設定は即座に有効；Athenaeum は既存の設定を上書きし、サーバーのデータフォルダのファイル <code>athenaeum-lokal.toml</code> に保存します。ガイドは ヘルプ → ドキュメント。",
    drucker_aktiv: "スキャナー有効",
    drucker_uri: "デバイス URI（検索またはサーバーで <code>scanimage -L</code> により決定）",
    drucker_suchen: "デバイスを検索",
    drucker_quelle: "ソース（既定；呼び出しごとに選択可）",
    drucker_format: "フォーマット",
    drucker_aufloesung: "解像度 dpi（75–1200）",
    drucker_speichern: "保存",
    drucker_testen: "テスト実行（1枚）",
    drucker_gespeichert: "保存し採用しました。",
    drucker_keine_antwort: "サーバーから応答なし。",
    drucker_suche_laeuft: "デバイスを検索中…",
    drucker_adresse: "アドレス：",
    drucker_klick: "クリックでアドレスを採用",
    drucker_keine_geraete: "デバイスが見つかりません – プリンターはネットワークですか？",
    drucker_uebernommen: "アドレス採用 – 今保存。",
    drucker_gefunden: " 個のデバイス – カードをクリックでアドレス採用。",
    drucker_nichts: "何も見つかりません。",
    drucker_test_laeuft: "テスト実行…1枚は時間がかかることがあります。",
    db_titel: "データベースと保存場所",
    db_hinweis: "Athenaeum が宝物を置く場所：データフォルダ、文書ライブラリ、メール保存。変更は次のサーバー起動で有効 – 移行がその後自らのでファイルを読み込みます。“サーバーフォルダを選択…”で<b>サーバー</b>のフォルダツリーをクリック可能に見られます：パスはサーバー上にあり、このマシン上にない – だからこのページはサーバーツリーを示しネイティブダイアログは出しません（それは誤ったマシンを閲覧します）。",
    db_daten_label: "データフォルダ（データベース、アーカイブ、設定）",
    db_bib_label: "文書の保存場所（ライブラリ）",
    db_mail_label: "メールの保存場所（メール保存）",
    db_waehle: "サーバーフォルダを選択…",
    db_leer: "空 = 既定",
    db_speichern: "パスを保存",
    db_up: "…上の階層へ",
    db_uebernehmen: "このフォルダを採用",
    db_zu: "選択を閉じる",
    db_standard: "既定：",
    db_ordner: "フォルダ：",
    db_keine_unter: "サブフォルダなし。",
    db_uebernommen_status: "フォルダ採用 – 今保存。",
    db_gespeichert: "保存しました。",
  },
};
function konfig_sprache() {
  const treffer = location.search.match(/[?&]lang=([a-z]{2})/);
  if (treffer) return treffer[1];
  const cookie = document.cookie.match(/(?:^|; )athenaeum_sprache=([^;]+)/);
  if (cookie && CONFIG_I18N[cookie[1]]) return cookie[1];
  return 'de';
}
function T(k) {
  const s = konfig_sprache();
  return (CONFIG_I18N[s] && CONFIG_I18N[s][k]) || CONFIG_I18N.de[k] || k;
}
function i18n_konfig_anwenden() {
  const s = konfig_sprache();
  const worte = CONFIG_I18N[s] || CONFIG_I18N.de;
  document.querySelectorAll('[data-i18n]').forEach(el => {
    const k = el.getAttribute('data-i18n');
    if (worte[k] !== undefined) el.innerHTML = worte[k];
  });
  document.querySelectorAll('[data-i18n-ph]').forEach(el => {
    const k = el.getAttribute('data-i18n-ph');
    if (worte[k] !== undefined) el.placeholder = worte[k];
  });
  document.documentElement.lang = s;
}