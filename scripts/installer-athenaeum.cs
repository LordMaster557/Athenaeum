// Athenaeum-Setup: der grafische Installer als echte WinForms-Exe (csc-
// Build, kein Konsolenfenster). Jeder Schritt ein Panel, Sprachwahl auf der
// ersten Seite, Werkzeug-Check, Live-Protokoll und Fortschrittsbalken; die
// letzte Seite ist "Installieren". Transparenz vor Tempo: jeder Schritt
// steht im Protokoll im Fenster.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.Text;
using System.Windows.Forms;

static class AthenaeumSetup
{
    static string lang = "de";
    static int schritt = 0;
    static string zielPfad = "";
    static bool serverStart = true;
    static TextBox zielTxt;
    static ComboBox comboSprache;

    static readonly Color Grund = Color.FromArgb(23, 18, 31);
    static readonly Color Karte = Color.FromArgb(34, 26, 46);
    static readonly Color Gold = Color.FromArgb(212, 175, 106);
    static readonly Color Hell = Color.FromArgb(232, 226, 240);
    // Fliesstext: bewusst heller als das alte Gedaempft - Kontrast fuer
    // lange Absaetze ist Pflicht, nicht Zierde.
    static readonly Color Gedaempft = Color.FromArgb(196, 189, 208);
    static readonly Color Deaktiviert = Color.FromArgb(138, 130, 152);

    static Form form;
    static Label lblSchritt, lblTitel;
    static Panel panInhalt;
    static RichTextBox txtLog;
    static ProgressBar balken;
    static Button knZurueck, knWeiter, knAbbrechen;

    static readonly Dictionary<string, Dictionary<string, string>> L = new Dictionary<string, Dictionary<string, string>>();

    static void Add(string l, string[][] zeilen)
    {
        var w = new Dictionary<string, string>();
        foreach (var z in zeilen) w[z[0]] = z[1];
        L[l] = w;
    }

    static void Woerterbuch()
    {
        Add("de", new[] {
            new[] { "schritt", "Schritt {0} von 7" },
            new[] { "willkommen", "Willkommen bei Athenaeum" },
            new[] { "willkommen_t", "Athenaeum ist ein selbst gehostetes Dokumentenmanagement: alles bleibt lokal, keine Cloud, keine Telemetrie. Dieses Setup richtet den Portable-Ordner ein – Schritt für Schritt sichtbar." },
            new[] { "sprache", "Sprache wählen" },
            new[] { "weiter", "Weiter >" },
            new[] { "zurueck", "< Zurück" },
            new[] { "abbrechen", "Abbrechen" },
            new[] { "installieren", "Installieren" },
            new[] { "hinweis_t", "Was hier passiert" },
            new[] { "hinweis_t_text", "Das Setup kopiert Server und App in einen neuen Ordner, legt Daten-Ordner und Basis-Config an und verknüpft Desktop- und Startmenü-Kürzel. Bestehende Daten bleiben unangetastet: der Ordner wird frisch angelegt, nie überschrieben." },
            new[] { "ziel_t", "Ziel-Ordner" },
            new[] { "ziel_t_text", "Wohin soll Athenaeum installiert werden? Empfohlen: ein eigener Ordner, z. B. auf einem Laufwerk mit Sicherung." },
            new[] { "ziel_label", "Ziel-Ordner:" },
            new[] { "ziel_waehlen", "Durchsuchen…" },
            new[] { "werk_t", "Werkzeuge prüfen" },
            new[] { "werk_t_text", "Athenaeum arbeitet mit externen Werkzeugen. Der Check zeigt, was vorhanden ist; fehlende werden genannt – nichts wird im Verborgenen installiert, was läuft steht im Protokoll." },
            new[] { "werk_pruefen", "Check ausführen" },
            new[] { "werk_ergebnis", "Ergebnis:" },
            new[] { "werk_ok", "OK" },
            new[] { "werk_fehlt", "FEHLT" },
            new[] { "master_t", "Master-Passwort (optional)" },
            new[] { "master_t_text", "Geheimnisse (Backup-Passwort, IMAP) ruhen verschlüsselt auf dem Server. Das Master-Passwort lässt sich hier noch nicht setzen – es folgt beim ersten Start in der Maske Sicherheit. Wichtig: es gehört in den Passwortmanager." },
            new[] { "install_t", "Installieren" },
            new[] { "install_t_text", "Klar? Dann wird installiert: jeder Schritt steht live im Protokoll unten." },
            new[] { "server_starten", "Server nach der Installation starten" },
            new[] { "fertig_t", "Fertig" },
            new[] { "fertig_t_text", "Athenaeum ist installiert. Starte die App über das Desktop-Kürzel oder den Launcher im Ziel-Ordner." },
            new[] { "fertig_knopf", "Fertig" },
            new[] { "log_bereit", "Bereit." },
            new[] { "log_kopiere", "Kopiere {0} …" },
            new[] { "log_ordner", "Lege Ordner an: {0}" },
            new[] { "log_config", "Schreibe Basis-Config: {0}" },
            new[] { "log_verknuepfung", "Lege Kürzel an: {0}" },
            new[] { "log_server", "Starte Server: {0} (PID {1})" },
            new[] { "log_fertig", "Installation abgeschlossen." },
            new[] { "fehler_ziel", "Bitte einen Zielpfad wählen." },
            new[] { "werk_intro", "Athenaeum für bestimmte Aufgaben mit externen Werkzeugen – erst das hier, dann der Check:" },
            new[] { "werk_ocr", "tesseract – OCR-Textebene für durchsuchbare Dokumente" },
            new[] { "werk_vorschau", "pdftoppm (poppler) – Vorschaubild der ersten Seite" },
            new[] { "werk_pdf", "qpdf – PDF-Werkzeuge: Teilen, Umbauen, Zusammenführen" },
            new[] { "werk_scan", "scanimage (sane-airscan) – treiberloser Scanner-Pull" },
            new[] { "master_label_neu", "Master-Passwort (neu, mindestens 8 Zeichen)" },
            new[] { "master_label_wieder", "Master-Passwort wiederholen" },
            new[] { "master_feld_hinweis", "Beide Felder leer lassen, um den Schritt zu überspringen – das Master-Passwort lässt sich auch beim ersten Start in der App-Maske Sicherheit setzen. Beim Installieren wird es verschlüsselt in der Maschinen-Config abgelegt (athenaeum-lokal.toml, Sektion [master])." },
            new[] { "log_master", "Schreibe Master-Passwort-Konfiguration: {0}" },
            new[] { "master_fehler_lang", "Master-Passwort zu kurz (mindestens 8 Zeichen) – übersprungen." },
            new[] { "master_fehler_abweich", "Master-Passwörter stimmen nicht überein – übersprungen." },
            new[] { "werk_ollama_t", "Ollama und die Modelle sind optional: Athenaeum laeuft auch ohne. Der Check meldet, ob Ollama antwortet, und nennt den Pull-Befehl fuer das empfohlene Modell." },
            new[] { "werk_check_nichts", "Der Check installiert nichts - er benennt nur, was da ist und was fehlt. Nachholen ueber winget oder die Paketquelle deines Systems, sichtbar im Protokoll." },
            new[] { "install_ollama", "Schritt 6 installiert Server, App, Config und Kuerzel - Ollama und die Modelle bewusst NICHT: die holst du dir optional selbst (siehe Werkzeuge-Schritt)." },
            new[] { "werk_nachholen", "Fehlende Werkzeuge mit winget nachholen (sichtbare Fenster)" },
            new[] { "werk_nachholen_go", "Nachholen starten" },
            new[] { "log_nachole", "Nachhole: {0}" },
            new[] { "log_nachole_kein", "Nicht über winget verfügbar: {0} – Paketquelle des Systems nutzen." },
        });
        Add("en", new[] {
            new[] { "schritt", "Step {0} of 7" },
            new[] { "willkommen", "Welcome to Athenaeum" },
            new[] { "willkommen_t", "Athenaeum is a self-hosted document management: everything stays local, no cloud, no telemetry. This setup installs the portable folder - step by step, visibly." },
            new[] { "sprache", "Choose language" },
            new[] { "weiter", "Next >" },
            new[] { "zurueck", "< Back" },
            new[] { "abbrechen", "Cancel" },
            new[] { "installieren", "Install" },
            new[] { "hinweis_t", "What happens here" },
            new[] { "hinweis_t_text", "The setup copies server and app into a new folder, creates data folder and base config, and adds desktop and start menu shortcuts. Existing data stays untouched: the folder is created fresh, never overwritten." },
            new[] { "ziel_t", "Target folder" },
            new[] { "ziel_t_text", "Where should Athenaeum be installed? Recommended: a dedicated folder, e.g. on a drive with backup." },
            new[] { "ziel_label", "Target folder:" },
            new[] { "ziel_waehlen", "Browse..." },
            new[] { "werk_t", "Check tools" },
            new[] { "werk_t_text", "Athenaeum works with external tools. The check shows what is present; missing ones are named - nothing is installed behind your back, what runs shows in the log." },
            new[] { "werk_pruefen", "Run check" },
            new[] { "werk_ergebnis", "Result:" },
            new[] { "werk_ok", "OK" },
            new[] { "werk_fehlt", "MISSING" },
            new[] { "master_t", "Master password (optional)" },
            new[] { "master_t_text", "Secrets (backup password, IMAP) rest encrypted on the server. The master password cannot be set here yet - it follows at first start in the Security mask. Important: it belongs in the password manager." },
            new[] { "install_t", "Install" },
            new[] { "install_t_text", "Ready? Then installation runs: every step live in the log below." },
            new[] { "server_starten", "Start server after installation" },
            new[] { "fertig_t", "Done" },
            new[] { "fertig_t_text", "Athenaeum is installed. Start the app via the desktop shortcut or the launcher in the target folder." },
            new[] { "fertig_knopf", "Finish" },
            new[] { "log_bereit", "Ready." },
            new[] { "log_kopiere", "Copying {0} ..." },
            new[] { "log_ordner", "Creating folder: {0}" },
            new[] { "log_config", "Writing base config: {0}" },
            new[] { "log_verknuepfung", "Creating shortcut: {0}" },
            new[] { "log_server", "Starting server: {0} (PID {1})" },
            new[] { "log_fertig", "Installation complete." },
            new[] { "fehler_ziel", "Please choose a target path." },
            new[] { "werk_intro", "Athenaeum uses external tools for specific tasks - first this, then the check:" },
            new[] { "werk_ocr", "tesseract - OCR text layer for searchable documents" },
            new[] { "werk_vorschau", "pdftoppm (poppler) - preview image of the first page" },
            new[] { "werk_pdf", "qpdf - PDF tools: split, rebuild, merge" },
            new[] { "werk_scan", "scanimage (sane-airscan) - driverless scanner pull" },
            new[] { "master_label_neu", "Master password (new, at least 8 characters)" },
            new[] { "master_label_wieder", "Repeat master password" },
            new[] { "master_feld_hinweis", "Leave both fields empty to skip this step - the master password can also be set at first start in the app's Security mask. When installing, it is deposited encrypted in the machine config (athenaeum-lokal.toml, section [master])." },
            new[] { "log_master", "Writing master password configuration: {0}" },
            new[] { "master_fehler_lang", "Master password too short (at least 8 characters) - skipped." },
            new[] { "master_fehler_abweich", "Master passwords do not match - skipped." },
            new[] { "werk_ollama_t", "Ollama and the models are optional: Athenaeum also runs without. The check reports whether Ollama answers and names the pull command for the recommended model." },
            new[] { "werk_check_nichts", "The check installs nothing - it only names what is there and what is missing. Fetch missing parts via winget or your system's package source, visibly in the log." },
            new[] { "install_ollama", "Step 6 installs server, app, config and shortcuts - Ollama and the models deliberately NOT: you fetch them optionally yourself (see tools step)." },
            new[] { "werk_nachholen", "Fetch missing tools via winget (visible windows)" },
            new[] { "werk_nachholen_go", "Start fetching" },
            new[] { "log_nachole", "Fetching: {0}" },
            new[] { "log_nachole_kein", "Not available via winget: {0} – use your system's package source." },
        });
        Add("zh", new[] {
            new[] { "schritt", "第 {0} / 7 步" },
            new[] { "willkommen", "欢迎使用 Athenaeum" },
            new[] { "willkommen_t", "Athenaeum 是自托管的文档管理：一切保持本地，无云、无遥测。本安装程序逐步、可见地搭建便携文件夹。" },
            new[] { "sprache", "选择语言" },
            new[] { "weiter", "下一步 >" },
            new[] { "zurueck", "< 上一步" },
            new[] { "abbrechen", "取消" },
            new[] { "installieren", "安装" },
            new[] { "hinweis_t", "这里会发生什么" },
            new[] { "hinweis_t_text", "安装程序将服务器和应用复制到新文件夹，创建数据文件夹和基础配置，并添加桌面和开始菜单快捷方式。现有数据保持不动：文件夹新建，绝不覆盖。" },
            new[] { "ziel_t", "目标文件夹" },
            new[] { "ziel_t_text", "Athenaeum 安装到哪里？建议：专用文件夹，例如带备份的磁盘。" },
            new[] { "ziel_label", "目标文件夹：" },
            new[] { "ziel_waehlen", "浏览..." },
            new[] { "werk_t", "检查工具" },
            new[] { "werk_t_text", "Athenaeum 依赖外部工具。检查会显示现有工具；缺失的会被点名，但不会暗中安装 - 所运行的都记录在日志中。" },
            new[] { "werk_pruefen", "运行检查" },
            new[] { "werk_ergebnis", "结果：" },
            new[] { "werk_ok", "存在" },
            new[] { "werk_fehlt", "缺失" },
            new[] { "master_t", "主密码（可选）" },
            new[] { "master_t_text", "秘密（备份密码、IMAP）在服务器上加密保存。主密码尚不能在此设置 - 它在首次启动时的安全页面中设置。重要：它应保存在密码管理器中。" },
            new[] { "install_t", "安装" },
            new[] { "install_t_text", "准备好了吗？安装立即运行：每一步都实时显示在下面的日志中。" },
            new[] { "server_starten", "安装后启动服务器" },
            new[] { "fertig_t", "完成" },
            new[] { "fertig_t_text", "Athenaeum 已安装。通过桌面快捷方式或目标文件夹中的启动器启动应用。" },
            new[] { "fertig_knopf", "完成" },
            new[] { "log_bereit", "就绪。" },
            new[] { "log_kopiere", "复制 {0} ..." },
            new[] { "log_ordner", "创建文件夹：{0}" },
            new[] { "log_config", "写入基础配置：{0}" },
            new[] { "log_verknuepfung", "创建快捷方式：{0}" },
            new[] { "log_server", "启动服务器：{0}（PID {1}）" },
            new[] { "log_fertig", "安装完成。" },
            new[] { "fehler_ziel", "请选择目标路径。" },
            new[] { "werk_intro", "Athenaeum 对特定任务使用外部工具 – 先看这里，再运行检查：" },
            new[] { "werk_ocr", "tesseract – OCR 文本层，使文档可搜索" },
            new[] { "werk_vorschau", "pdftoppm（poppler）– 首页预览图" },
            new[] { "werk_pdf", "qpdf – PDF 工具：拆分、重建、合并" },
            new[] { "werk_scan", "scanimage（sane-airscan）– 无驱动扫描仪拉取" },
            new[] { "master_label_neu", "主密码（新，至少 8 个字符）" },
            new[] { "master_label_wieder", "重复主密码" },
            new[] { "master_feld_hinweis", "两个字段都留空即可跳过此步骤 – 主密码也可以在首次启动时的应用安全页面中设置。安装时会加密存入机器配置（athenaeum-lokal.toml，[master] 节）。" },
            new[] { "log_master", "写入主密码配置：{0}" },
            new[] { "master_fehler_lang", "主密码太短（至少 8 个字符）– 已跳过。" },
            new[] { "master_fehler_abweich", "主密码不一致 – 已跳过。" },
            new[] { "werk_ollama_t", "Ollama 与模型是可选的：Athenaeum 没有它们也能运行。检查会报告 Ollama 是否应答，并给出推荐模型的拉取命令。" },
            new[] { "werk_check_nichts", "检查不安装任何东西 – 它只说明存在什么、缺什么。缺失部分通过 winget 或系统包来源补齐，并在日志中可见。" },
            new[] { "install_ollama", "第 6 步安装服务器、应用、配置和快捷方式 – Ollama 与模型刻意不安装：请自行可选获取（见工具步骤）。" },
            new[] { "werk_nachholen", "通过 winget 补齐缺失工具（可见窗口）" },
            new[] { "werk_nachholen_go", "开始补齐" },
            new[] { "log_nachole", "补齐中：{0}" },
            new[] { "log_nachole_kein", "winget 不可用：{0} – 请使用系统包来源。" },
        });
        Add("ja", new[] {
            new[] { "schritt", "ステップ {0} / 7" },
            new[] { "willkommen", "ようこそ Athenaeum へ" },
            new[] { "willkommen_t", "Athenaeum はセルフホストの文書管理：すべてローカルのまま、クラウドなし、テレメトリなし。このセットアップはポータブル フォルダーを段階的に、目に見えるように構築します。" },
            new[] { "sprache", "言語を選択" },
            new[] { "weiter", "次へ >" },
            new[] { "zurueck", "< 戻る" },
            new[] { "abbrechen", "キャンセル" },
            new[] { "installieren", "インストール" },
            new[] { "hinweis_t", "ここで起こること" },
            new[] { "hinweis_t_text", "セットアップはサーバーとアプリを新しいフォルダーへコピーし、データ フォルダーと基本設定を作成し、デスクトップとスタート メニューのショートカットを追加します。既存のデータは変わりません：フォルダーは新規作成され、上書きされることはありません。" },
            new[] { "ziel_t", "目標フォルダー" },
            new[] { "ziel_t_text", "Athenaeum をどこへインストールしますか？推奨：専用のフォルダー、例えばバックアップのあるディスク。" },
            new[] { "ziel_label", "目標フォルダー：" },
            new[] { "ziel_waehlen", "参照..." },
            new[] { "werk_t", "ツールを確認" },
            new[] { "werk_t_text", "Athenaeum は外部ツールと連携します。確認は存在するツールを示します；欠けているものは名指ししますが、隠れて何もインストールしません - 動いたものはログに残ります。" },
            new[] { "werk_pruefen", "確認を実行" },
            new[] { "werk_ergebnis", "結果：" },
            new[] { "werk_ok", "あり" },
            new[] { "werk_fehlt", "なし" },
            new[] { "master_t", "マスターパスワード（任意）" },
            new[] { "master_t_text", "秘密（バックアップ パスワード、IMAP）はサーバー上で暗号化されて休息します。マスター パスワードはまだここで設定できません - 初回起動時のセキュリティ画面で設定します。重要：それはパスワード マネージャーに保管してください。" },
            new[] { "install_t", "インストール" },
            new[] { "install_t_text", "準備はよければインストールを実行します：各ステップが下のログにライブで表示されます。" },
            new[] { "server_starten", "インストール後にサーバーを起動" },
            new[] { "fertig_t", "完了" },
            new[] { "fertig_t_text", "Athenaeum はインストール済みです。デスクトップのショートカットまたは目標フォルダーのランチャーからアプリを起動してください。" },
            new[] { "fertig_knopf", "完了" },
            new[] { "log_bereit", "準備完了。" },
            new[] { "log_kopiere", "コピー中 {0} ..." },
            new[] { "log_ordner", "フォルダー作成：{0}" },
            new[] { "log_config", "基本設定を書き込み：{0}" },
            new[] { "log_verknuepfung", "ショートカット作成：{0}" },
            new[] { "log_server", "サーバー起動：{0}（PID {1}）" },
            new[] { "log_fertig", "インストール完了。" },
            new[] { "fehler_ziel", "目標パスを選択してください。" },
            new[] { "werk_intro", "Athenaeum は特定のタスクに外部ツールを使用します – まずこちら、その後がチェック：" },
            new[] { "werk_ocr", "tesseract – 検索可能な文書のための OCR テキスト層" },
            new[] { "werk_vorschau", "pdftoppm（poppler）– 最初のページのプレビュー画像" },
            new[] { "werk_pdf", "qpdf – PDF ツール：分割、再構築、結合" },
            new[] { "werk_scan", "scanimage（sane-airscan）– ドライバーなしスキャナー pull" },
            new[] { "master_label_neu", "マスターパスワード（新規、8 文字以上）" },
            new[] { "master_label_wieder", "マスターパスワードを繰り返し" },
            new[] { "master_feld_hinweis", "両方の欄を空のままにするとこのステップをスキップします – マスター パスワードは初回起動時のアプリのセキュリティ画面でも設定できます。インストール時に暗号化してマシン設定（athenaeum-lokal.toml、[master] セクション）に保管されます。" },
            new[] { "log_master", "マスターパスワード設定を書き込み：{0}" },
            new[] { "master_fehler_lang", "マスター パスワードが短すぎます（8 文字以上）– スキップしました。" },
            new[] { "master_fehler_abweich", "マスター パスワードが一致しません – スキップしました。" },
            new[] { "werk_ollama_t", "Ollama とモデルは任意：Athenaeum はなくても動きます。チェックは Ollama が応答するかどうかを報告し、推奨モデルの pull コマンドを示します。" },
            new[] { "werk_check_nichts", "チェックは何もインストールしません – あるものと欠けているものだけを名指しします。欠けているものは winget またはシステムの package source から、ログに見えて追ってください。" },
            new[] { "install_ollama", "ステップ 6 はサーバー、アプリ、設定、ショートカットをインストールします – Ollama とモデルは意図的にインストールしません：任意で自分で取得してください（ツールステップ参照）。" },
            new[] { "werk_nachholen", "不足しているツールを winget で補う（command window が開く）" },
            new[] { "werk_nachholen_go", "実行" },
            new[] { "log_nachole", "実行：{0}" },
            new[] { "log_nachole_kein", "winget で手に入らない：{0} – システムの package source を利用してください。" },
        });
    }

    static string T(string k)
    {
        Dictionary<string, string> w;
        if (!L.TryGetValue(lang, out w)) w = L["de"];
        string v;
        if (!w.TryGetValue(k, out v)) { L["de"].TryGetValue(k, out v); }
        return v ?? k;
    }

    static string Format(string k, params object[] a)
    {
        return string.Format(T(k), a);
    }

    // ------------------------------------------------------------ Master-Krypto
    // Die Tafel schreibt dieselbe Form wie der Server (salt/iv/blob/mac als
    // Hex unter [master] in athenaeum-lokal.toml); der blob traegt das
    // migrierte Geheimnis (leer), das Master-Passwort leitet nur die
    // Schluessel ab - genau wie im Serverkern.

    static byte[] HmacSchluessel(byte[] key, byte[] data)
    {
        using (var h = new System.Security.Cryptography.HMACSHA256(key)) return h.ComputeHash(data);
    }

    static byte[] Anhaengen(byte[] a, byte[] b)
    {
        var r = new byte[a.Length + b.Length];
        Array.Copy(a, 0, r, 0, a.Length);
        Array.Copy(b, 0, r, a.Length, b.Length);
        return r;
    }

    /// Minimaler Launcher fuer die installierte Instanz, falls kein Bundle
    /// danebenliegt: Server starten, warten, App oeffnen - sichtbar.
    static string LauncherText()
    {
        var sb = new StringBuilder();
        sb.AppendLine("@echo off");
        sb.AppendLine("chcp 65001 >nul");
        sb.AppendLine("cd /d \"%~dp0\"");
        sb.AppendLine("if not exist server\\athenaeum-server.exe (");
        sb.AppendLine("  echo FEHLER: server\\athenaeum-server.exe fehlt.");
        sb.AppendLine("  pause");
        sb.AppendLine("  exit /b 1");
        sb.AppendLine(")");
        sb.AppendLine("start \"Athenaeum-Server\" /min \"%~dp0server\\athenaeum-server.exe\"");
        sb.AppendLine("ping -n 3 127.0.0.1 >nul");
        sb.AppendLine("start \"\" \"%~dp0app\\athenaeum-app.exe\"");
        return sb.ToString();
    }

    static string Hexen(byte[] b)
    {
        var sb = new StringBuilder();
        foreach (byte x in b) sb.Append(x.ToString("x2"));
        return sb.ToString();
    }

    /// Die 64 Bytes Schluesselmaterial: pro Block 0/1 eine HMAC-Kette ueber
    /// 200 000 Runden (salt || Block-Nummer als Start, danach xor-Hopscotch).
    static void MasterMaterial(string master, byte[] salt, out byte[] verschluesselung, out byte[] macSchluessel)
    {
        byte[] key = Encoding.UTF8.GetBytes(master);
        var material = new byte[64];
        for (int block = 0; block < 2; block++)
        {
            byte[] t = HmacSchluessel(key, Anhaengen(salt, new byte[] { (byte)(block >> 24), (byte)(block >> 16), (byte)(block >> 8), (byte)block }));
            for (int runde = 1; runde < 200000; runde++)
            {
                byte[] naechster = HmacSchluessel(key, t);
                for (int j = 0; j < 32; j++) t[j] ^= naechster[j];
            }
            Array.Copy(t, 0, material, block * 32, 32);
        }
        verschluesselung = new byte[32];
        macSchluessel = new byte[32];
        Array.Copy(material, 0, verschluesselung, 0, 32);
        Array.Copy(material, 32, macSchluessel, 0, 32);
    }

    static string MasterTafel(string master)
    {
        byte[] salt = new byte[16];
        byte[] iv = new byte[16];
        using (var rng = System.Security.Cryptography.RandomNumberGenerator.Create())
        {
            rng.GetBytes(salt);
            rng.GetBytes(iv);
        }
        byte[] enc, mack;
        MasterMaterial(master, salt, out enc, out mack);
        byte[] ct;
        using (var aes = System.Security.Cryptography.Aes.Create())
        {
            aes.Key = enc;
            aes.IV = iv;
            aes.Mode = System.Security.Cryptography.CipherMode.CBC;
            aes.Padding = System.Security.Cryptography.PaddingMode.PKCS7;
            using (var transform = aes.CreateEncryptor())
                ct = transform.TransformFinalBlock(new byte[0], 0, 0);
        }
        byte[] mac = HmacSchluessel(mack, Anhaengen(iv, ct));
        return "[master]\r\nsalt = \"" + Hexen(salt) + "\"\r\niv = \"" + Hexen(iv) + "\"\r\nblob = \"" + Hexen(ct) + "\"\r\nmac = \"" + Hexen(mac) + "\"\r\n";
    }

    /// Eine eingebettete Ressource (csc /resource) als Bytes; null, wenn
    /// die Exe ohne Bundle gebaut wurde.
    static byte[] Resource(string name)
    {
        var asm = System.Reflection.Assembly.GetExecutingAssembly();
        using (Stream s = asm.GetManifestResourceStream(name))
        {
            if (s == null) return null;
            var b = new byte[s.Length];
            int gelesen = 0;
            while (gelesen < b.Length)
            {
                int n = s.Read(b, gelesen, b.Length - gelesen);
                if (n <= 0) break;
                gelesen += n;
            }
            return b;
        }
    }

    static void Log(string text)
    {
        txtLog.SelectionStart = txtLog.TextLength;
        txtLog.SelectionColor = Hell;
        txtLog.AppendText((txtLog.TextLength > 0 ? "\r\n" : "") + text);
        txtLog.ScrollToCaret();
    }

    static void ClearPanel() { panInhalt.Controls.Clear(); }

    static Label MakeLabel(string text, int y, int height, Color farbe)
    {
        var l = new Label();
        l.Location = new Point(0, y);
        l.Size = new Size(740, height);
        l.Text = text;
        l.ForeColor = farbe;
        l.Font = new Font("Segoe UI", 10);
        panInhalt.Controls.Add(l);
        return l;
    }

    static Button MakeButton(string text, Point pos, Size size, EventHandler handler)
    {
        var b = new Button();
        b.Location = pos;
        b.Size = size;
        b.Text = text;
        b.FlatStyle = FlatStyle.Flat;
        b.FlatAppearance.BorderColor = Gold;
        b.ForeColor = Gold;
        b.BackColor = Karte;
        b.Font = new Font("Segoe UI", 9.5f);
        if (handler != null) b.Click += handler;
        panInhalt.Controls.Add(b);
        return b;
    }

    // ------------------------------------------------------------ Schritte
    static void Seite0()
    {
        ClearPanel();
        MakeLabel(T("willkommen_t"), 0, 90, Gedaempft);
        var l = new Label();
        l.Location = new Point(0, 100);
        l.Size = new Size(240, 24);
        l.Text = T("sprache");
        l.ForeColor = Gold;
        l.Font = new Font("Segoe UI", 10);
        panInhalt.Controls.Add(l);
        comboSprache = new ComboBox();
        comboSprache.Location = new Point(0, 128);
        comboSprache.Size = new Size(160, 28);
        comboSprache.DropDownStyle = ComboBoxStyle.DropDownList;
        comboSprache.Items.AddRange(new object[] { "Deutsch", "English", "中文", "日本語" });
        comboSprache.SelectedIndex = Array.IndexOf(new[] { "de", "en", "zh", "ja" }, lang);
        comboSprache.SelectedIndexChanged += delegate {
            lang = new[] { "de", "en", "zh", "ja" }[comboSprache.SelectedIndex];
            Zeichne();
        };
        panInhalt.Controls.Add(comboSprache);
    }

    static void Seite1()
    {
        ClearPanel();
        MakeLabel(T("hinweis_t_text"), 0, 220, Gedaempft);
    }

    static void Seite2()
    {
        ClearPanel();
        MakeLabel(T("ziel_t_text"), 0, 60, Gedaempft);
        var l = new Label();
        l.Location = new Point(0, 70);
        l.Size = new Size(240, 24);
        l.Text = T("ziel_label");
        l.ForeColor = Gold;
        l.Font = new Font("Segoe UI", 10);
        panInhalt.Controls.Add(l);
        zielTxt = new TextBox();
        zielTxt.Location = new Point(0, 98);
        zielTxt.Size = new Size(560, 28);
        zielTxt.Text = zielPfad;
        panInhalt.Controls.Add(zielTxt);
        MakeButton(T("ziel_waehlen"), new Point(580, 96), new Size(150, 30), delegate {
            using (var dlg = new FolderBrowserDialog())
            {
                if (dlg.ShowDialog() == DialogResult.OK) { zielTxt.Text = dlg.SelectedPath; zielPfad = dlg.SelectedPath; }
            }
        });
    }

    static void Seite3()
    {
        ClearPanel();
        // Erst das Was und Warum, dann der Check: die Werkzeug-Liste steht
        // vor dem Knopf, nicht hinter ihm.
        // Hoehen bewusst gross genug fuer zweizeilige Texte:Labels mit
        // fester Hoehe schneiden ab, wenn die Zeile umbricht.
        MakeLabel(T("werk_t_text"), 0, 44, Gedaempft);
        MakeLabel(T("werk_intro"), 46, 22, Hell);
        MakeLabel(T("werk_ocr"), 70, 20, Gedaempft);
        MakeLabel(T("werk_vorschau"), 92, 20, Gedaempft);
        MakeLabel(T("werk_pdf"), 114, 20, Gedaempft);
        MakeLabel(T("werk_scan"), 136, 20, Gedaempft);
        MakeLabel(T("werk_ollama_t"), 160, 44, Gedaempft);
        MakeLabel(T("werk_check_nichts"), 206, 44, Hell);
        MakeButton(T("werk_pruefen"), new Point(0, 254), new Size(200, 30), delegate {
            Log(T("werk_ergebnis"));
            foreach (string w in new[] { "tesseract", "pdftoppm", "qpdf", "scanimage" })
            {
                bool da = false;
                try
                {
                    var p = new Process();
                    p.StartInfo.FileName = "where.exe";
                    p.StartInfo.Arguments = w;
                    p.StartInfo.UseShellExecute = false;
                    p.StartInfo.RedirectStandardOutput = true;
                    p.Start();
                    da = !p.StandardOutput.ReadToEnd().Trim().Equals("", StringComparison.Ordinal) && p.WaitForExit(4000);
                }
                catch { da = false; }
                Log("  " + w.PadRight(12) + " " + (da ? T("werk_ok") : T("werk_fehlt")));
                if (!da)
                {
                    Log("     nachholen: winget search " + w + " (oder Paketquelle des Systems)");
                    fehlend.Add(w);
                }
            }
            // Ollama: optional, aber der Check soll ehrlich melden, ob es
            // antwortet - und den Pull-Befehl fuer das empfohlene Modell nennen.
            bool ollamaDa = false;
            try
            {
                using (var tcp = new System.Net.Sockets.TcpClient())
                {
                    ollamaDa = tcp.ConnectAsync("127.0.0.1", 11434).Wait(400);
                }
            }
            catch { ollamaDa = false; }
            if (ollamaDa)
            {
                Log("  ollama       OK (127.0.0.1:11434)");
                Log("     Modell (optional): ollama pull qwen2.5:7b-instruct-q4_K_M");
            }
            else
            {
                Log("  ollama       FEHLT (optional) - https://ollama.com; Modell danach: ollama pull qwen2.5:7b-instruct-q4_K_M");
                fehlend.Add("ollama");
            }
            // Nach dem Check die Frage: ob und was gleich mit installiert
            // werden soll - Haken vorab fuer alles, das winget kennt.
            if (chkNach != null && fehlend.Count > 0) chkNach.Checked = true;
        });
        chkNach = new CheckBox();
        chkNach.Location = new Point(0, 292);
        chkNach.Size = new Size(740, 24);
        chkNach.Text = T("werk_nachholen");
        chkNach.ForeColor = Hell;
        chkNach.Font = new Font("Segoe UI", 9.5f);
        panInhalt.Controls.Add(chkNach);
        MakeButton(T("werk_nachholen_go"), new Point(0, 318), new Size(260, 30), delegate { Nachhole(); });
    }

    static TextBox masterTxt1, masterTxt2;
    static CheckBox chkNach;
    static readonly List<string> fehlend = new List<string>();
    // Winget-Ids fuer die Nachhol-Frage: nur echte Paketnamen, der Rest
    // wird ehrlich als "nicht ueber winget" gemeldet.
    static readonly Dictionary<string, string> WingetIds = new Dictionary<string, string>
    {
        { "tesseract", "UB-Mannheim.TesseractOCR" },
        { "pdftoppm", "oschwartz10612.Poppler" },
        { "ollama", "Ollama.Ollama" },
    };

    /// Die markierten fehlenden Komponenten mit winget nachholen - die
    /// Befehle laufen sichtbar in eigenen Fenstern, nichts im Verborgenen.
    static void Nachhole()
    {
        if (chkNach == null || !chkNach.Checked) { Log("  (Kein Haken - nichts nachzuholen.)"); return; }
        foreach (string w in fehlend)
        {
            string id;
            if (WingetIds.TryGetValue(w, out id))
            {
                Log(Format("log_nachole", "winget install --id " + id + " -e"));
                var psi = new ProcessStartInfo("cmd.exe", "/k winget install --id " + id + " -e --accept-source-agreements");
                psi.UseShellExecute = true;
                Process.Start(psi);
            }
            else
            {
                Log(Format("log_nachole_kein", w));
            }
        }
    }

    static void Seite4()
    {
        ClearPanel();
        MakeLabel(T("master_t_text"), 0, 0, Gedaempft);
        MakeLabel(T("master_feld_hinweis"), 0, 70, Gedaempft);
        var l1 = new Label();
        l1.Location = new Point(0, 148);
        l1.Size = new Size(420, 22);
        l1.Text = T("master_label_neu");
        l1.ForeColor = Gold;
        l1.Font = new Font("Segoe UI", 9.5f);
        panInhalt.Controls.Add(l1);
        masterTxt1 = new TextBox();
        masterTxt1.Location = new Point(0, 172);
        masterTxt1.Size = new Size(320, 26);
        masterTxt1.UseSystemPasswordChar = true;
        masterTxt1.BackColor = Color.FromArgb(27, 21, 38);
        masterTxt1.ForeColor = Hell;
        panInhalt.Controls.Add(masterTxt1);
        var l2 = new Label();
        l2.Location = new Point(0, 204);
        l2.Size = new Size(420, 22);
        l2.Text = T("master_label_wieder");
        l2.ForeColor = Gold;
        l2.Font = new Font("Segoe UI", 9.5f);
        panInhalt.Controls.Add(l2);
        masterTxt2 = new TextBox();
        masterTxt2.Location = new Point(0, 228);
        masterTxt2.Size = new Size(320, 26);
        masterTxt2.UseSystemPasswordChar = true;
        masterTxt2.BackColor = Color.FromArgb(27, 21, 38);
        masterTxt2.ForeColor = Hell;
        panInhalt.Controls.Add(masterTxt2);
    }

    static void Seite5()
    {
        ClearPanel();
        MakeLabel(T("install_t_text"), 0, 60, Gedaempft);
        MakeLabel(T("install_ollama"), 66, 40, Hell);
        var chk = new CheckBox();
        chk.Location = new Point(0, 116);
        chk.Size = new Size(420, 26);
        chk.Text = T("server_starten");
        chk.Checked = serverStart;
        chk.ForeColor = Hell;
        chk.Font = new Font("Segoe UI", 10);
        chk.CheckedChanged += delegate { serverStart = chk.Checked; };
        panInhalt.Controls.Add(chk);
    }

    static void Seite6()
    {
        ClearPanel();
        MakeLabel(T("fertig_t_text"), 0, 120, Gedaempft);
    }

    /// Installations-Kern, gekapselt: ein Fehler im Lauf darf den Wizard
    /// nicht zu Fall bringen, sondern landet als Zeile im Protokoll.
    static void Installiere()
    {
        try
        {
            InstalliereKern();
        }
        catch (Exception e)
        {
            Log("FEHLER: " + e.Message);
        }
    }

    static void InstalliereKern()
    {
        if (string.IsNullOrEmpty(zielPfad)) { Log("FEHLER: " + T("fehler_ziel")); return; }
        balken.Value = 0;
        int schritte = 6;
        int i = 0;
        string zielAth = Path.Combine(zielPfad, "athenaeum");
        Log(Format("log_ordner", zielAth));
        foreach (string ordner in new[] { zielAth, Path.Combine(zielAth, "daten"), Path.Combine(zielAth, "eingang"), Path.Combine(zielAth, "scripts"), Path.Combine(zielAth, "icons"), Path.Combine(zielAth, "server"), Path.Combine(zielAth, "app") })
        {
            if (!Directory.Exists(ordner)) Directory.CreateDirectory(ordner);
            i++; balken.Value = Math.Min(100, 100 * i / schritte);
        }
        string bundle = Directory.GetParent(Directory.GetParent(Application.ExecutablePath).FullName).FullName;
        foreach (string[] paar in new[] {
            new[] { "server\\athenaeum-server.exe", "server\\athenaeum-server.exe", "athenaeum-server.exe" },
            new[] { "app\\athenaeum-app.exe", "app\\athenaeum-app.exe", "athenaeum-app.exe" } })
        {
            string quelle = Path.Combine(bundle, paar[0]);
            string zielDatei = Path.Combine(zielAth, paar[1]);
            if (File.Exists(quelle))
            {
                Log(Format("log_kopiere", paar[0]));
                File.Copy(quelle, zielDatei, true);
            }
            else
            {
                // Ohne Bundle daneben (Standalon-Setup.exe): die Binaries
                // liegen als eingebettete Ressourcen in der Exe selbst.
                byte[] data = Resource(paar[2]);
                if (data != null)
                {
                    Log(Format("log_kopiere", paar[2] + " (eingebettet)"));
                    File.WriteAllBytes(zielDatei, data);
                }
                else
                {
                    Log("FEHLER: fehlt im Bundle: " + paar[0]);
                }
            }
            i++; balken.Value = Math.Min(100, 100 * i / schritte);
        }
        string config = Path.Combine(zielAth, "daten", "athenaeum.toml");
        if (!File.Exists(config))
        {
            Log(Format("log_config", config));
            File.WriteAllText(config, "port = 8420\r\nbind = \"0.0.0.0\"\r\ndata_dir = \"daten\"\r\n[scan]\r\naktiv = false\r\n", new UTF8Encoding(false));
        }
        i++; balken.Value = Math.Min(100, 100 * i / schritte);
        // Master-Passwort: nur wenn beide Felder gefuellt und gleich und
        // lang genug; sonst ehrlich uebersprungen mit Meldung im Protokoll.
        string pw1 = masterTxt1 != null ? masterTxt1.Text : "";
        string pw2 = masterTxt2 != null ? masterTxt2.Text : "";
        if (!string.IsNullOrEmpty(pw1) || !string.IsNullOrEmpty(pw2))
        {
            if (pw1.Length < 8 || pw1 != pw2)
            {
                Log(pw1.Length < 8 ? T("master_fehler_lang") : T("master_fehler_abweich"));
            }
            else
            {
                string lokal = Path.Combine(zielAth, "daten", "athenaeum-lokal.toml");
                if (!File.Exists(lokal))
                {
                    Log(Format("log_master", lokal));
                    File.WriteAllText(lokal, MasterTafel(pw1), new UTF8Encoding(false));
                }
                else
                {
                    Log("  athenaeum-lokal.toml existiert bereits - Master uebersprungen.");
                }
            }
        }
        // Icons und Launcher in die Installation: das Kuerzel zeigt auf den
        // Launcher (startet den Server mit), das Icon kommt aus dem Bundle
        // oder aus den eingebetteten Ressourcen.
        string iconZiel = Path.Combine(zielAth, "icons");
        foreach (string ic in new[] { "icon.ico", "icon.png" })
        {
            string q = Path.Combine(bundle, "icons", ic);
            string z = Path.Combine(iconZiel, ic);
            if (File.Exists(q)) { File.Copy(q, z, true); }
            else
            {
                byte[] dat = Resource("athenaeum-" + ic);
                if (dat != null) File.WriteAllBytes(z, dat);
            }
        }
        string launcher = Path.Combine(zielAth, "Athenaeum-Start.cmd");
        if (!File.Exists(launcher))
        {
            string qCmd = Path.Combine(bundle, "Athenaeum-Start.cmd");
            if (File.Exists(qCmd)) File.Copy(qCmd, launcher, true);
            else File.WriteAllText(launcher, LauncherText(), new UTF8Encoding(false));
        }
        string knpfad = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Desktop), "Athenaeum.lnk");
        Log(Format("log_verknuepfung", knpfad));
        try
        {
            Type wsTyp = Type.GetTypeFromProgID("WScript.Shell");
            dynamic ws = Activator.CreateInstance(wsTyp);
            dynamic lnk = ws.CreateShortcut(knpfad);
            lnk.TargetPath = launcher;
            lnk.WorkingDirectory = zielAth;
            lnk.IconLocation = Path.Combine(zielAth, "icons", "icon.ico");
            lnk.Save();
        }
        catch (Exception e) { Log("  Kuerzel fehlgeschlagen: " + e.Message); }
        i++; balken.Value = Math.Min(100, 100 * i / schritte);
        if (serverStart)
        {
            string exe = Path.Combine(zielAth, "server", "athenaeum-server.exe");
            if (File.Exists(exe))
            {
                var psi = new ProcessStartInfo(exe, "");
                psi.WorkingDirectory = Path.Combine(zielAth, "server");
                psi.WindowStyle = ProcessWindowStyle.Minimized;
                var proc = Process.Start(psi);
                Log(Format("log_server", exe, proc.Id));
            }
        }
        i++; balken.Value = 100;
        Log(T("log_fertig"));
        schritt = 6;
        Zeichne();
    }

    static void Zeichne()
    {
        lblSchritt.Text = Format("schritt", schritt + 1);
        ClearPanel();
        switch (schritt)
        {
            case 0: lblTitel.Text = T("willkommen"); Seite0(); break;
            case 1: lblTitel.Text = T("hinweis_t"); Seite1(); break;
            case 2: lblTitel.Text = T("ziel_t"); Seite2(); break;
            case 3: lblTitel.Text = T("werk_t"); Seite3(); break;
            case 4: lblTitel.Text = T("master_t"); Seite4(); break;
            case 5: lblTitel.Text = T("install_t"); Seite5(); break;
            case 6: lblTitel.Text = T("fertig_t"); Seite6(); break;
        }
        knZurueck.Text = T("zurueck");
        // Auf der ersten Seite gibt es kein Zurueck: der Knopf fehlt dort
        // ganz, statt verblassen zu duerfen.
        knZurueck.Visible = schritt > 0;
        knZurueck.Enabled = schritt > 0 && schritt < 6;
        // Deaktivierte Knöpfe bleiben sichtbar ordentlich statt verblassen.
        knZurueck.ForeColor = knZurueck.Enabled ? Gold : Deaktiviert;
        knZurueck.FlatAppearance.BorderColor = knZurueck.Enabled ? Gold : Deaktiviert;
        knAbbrechen.Text = T("abbrechen");
        knWeiter.Text = schritt == 5 ? T("installieren") : (schritt == 6 ? T("fertig_knopf") : T("weiter"));
    }

    [STAThread]
    static void Main()
    {
        Woerterbuch();
        Application.EnableVisualStyles();
        form = new Form();
        form.Text = "Athenaeum - Setup";
        form.StartPosition = FormStartPosition.CenterScreen;
        form.ClientSize = new Size(780, 670);
        form.BackColor = Grund;
        form.FormBorderStyle = FormBorderStyle.FixedDialog;
        form.MaximizeBox = false;

        lblSchritt = new Label();
        lblSchritt.Location = new Point(20, 14);
        lblSchritt.Size = new Size(740, 20);
        lblSchritt.ForeColor = Gedaempft;
        lblSchritt.Font = new Font("Segoe UI", 9);
        lblTitel = new Label();
        lblTitel.Location = new Point(20, 36);
        lblTitel.Size = new Size(740, 30);
        lblTitel.ForeColor = Gold;
        lblTitel.Font = new Font("Segoe UI", 15, FontStyle.Bold);
        panInhalt = new Panel();
        panInhalt.Location = new Point(20, 72);
        panInhalt.Size = new Size(740, 350);
        txtLog = new RichTextBox();
        txtLog.Location = new Point(20, 430);
        txtLog.Size = new Size(740, 170);
        txtLog.ReadOnly = true;
        txtLog.BackColor = Color.FromArgb(18, 14, 26);
        txtLog.ForeColor = Hell;
        txtLog.Font = new Font("Consolas", 9);
        txtLog.BorderStyle = BorderStyle.FixedSingle;
        balken = new ProgressBar();
        balken.Location = new Point(20, 606);
        balken.Size = new Size(740, 10);
        knZurueck = new Button();
        knZurueck.Location = new Point(20, 626);
        knZurueck.Size = new Size(120, 32);
        knWeiter = new Button();
        knWeiter.Location = new Point(640, 626);
        knWeiter.Size = new Size(120, 32);
        knAbbrechen = new Button();
        knAbbrechen.Location = new Point(510, 626);
        knAbbrechen.Size = new Size(120, 32);
        foreach (Button c in new Button[] { knZurueck, knWeiter, knAbbrechen })
        {
            c.FlatStyle = FlatStyle.Flat;
            c.FlatAppearance.BorderColor = Gold;
            c.ForeColor = Gold;
            c.BackColor = Karte;
            form.Controls.Add(c);
        }
        foreach (Control c in new Control[] { lblSchritt, lblTitel, panInhalt, txtLog, balken }) form.Controls.Add(c);

        knZurueck.Click += delegate { if (schritt > 0) { schritt--; Zeichne(); } };
        knWeiter.Click += delegate {
            if (schritt == 5) { Installiere(); return; }
            if (schritt == 2 && zielTxt != null) zielPfad = zielTxt.Text;
            if (schritt < 6) { schritt++; Zeichne(); }
            else form.Close();
        };
        knAbbrechen.Click += delegate { form.Close(); };

        Log(T("log_bereit"));
        Zeichne();
        Application.Run(form);
    }
}