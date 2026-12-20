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
    static readonly Color Gedaempft = Color.FromArgb(154, 143, 168);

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
            new[] { "willkommen_t", "Athenaeum ist ein selbst gehostetes Dokumentenmanagement: alles bleibt lokal, keine Cloud, keine Telemetrie. Dieses Setup richtet den Portable-Ordner ein - Schritt fuer Schritt sichtbar." },
            new[] { "sprache", "Sprache waehlen" },
            new[] { "weiter", "Weiter >" },
            new[] { "zurueck", "< Zurueck" },
            new[] { "abbrechen", "Abbrechen" },
            new[] { "installieren", "Installieren" },
            new[] { "hinweis_t", "Was hier passiert" },
            new[] { "hinweis_t_text", "Das Setup kopiert Server und App in einen neuen Ordner, legt Daten-Ordner und Basis-Config an und verknuepft Desktop- und Startmenue-Kuerzel. Bestehende Daten bleiben unangetastet: der Ordner wird frisch angelegt, nie ueberschrieben." },
            new[] { "ziel_t", "Ziel-Ordner" },
            new[] { "ziel_t_text", "Wohin soll Athenaeum installiert werden? Empfohlen: ein eigener Ordner, z. B. auf einem Laufwerk mit Sicherung." },
            new[] { "ziel_label", "Ziel-Ordner:" },
            new[] { "ziel_waehlen", "Durchsuchen..." },
            new[] { "werk_t", "Werkzeuge pruefen" },
            new[] { "werk_t_text", "Athenaeum arbeitet mit externen Werkzeugen. Der Check zeigt, was vorhanden ist; fehlende werden genannt - nichts wird im Verborgenen installiert, was laeuft steht im Protokoll." },
            new[] { "werk_pruefen", "Check ausfuehren" },
            new[] { "werk_ergebnis", "Ergebnis:" },
            new[] { "werk_ok", "OK" },
            new[] { "werk_fehlt", "FEHLT" },
            new[] { "master_t", "Master-Passwort (optional)" },
            new[] { "master_t_text", "Geheimnisse (Backup-Passwort, IMAP) ruhen verschluesselt auf dem Server. Das Master-Passwort laesst sich hier noch nicht setzen - es folgt beim ersten Start in der Maske Sicherheit. Wichtig: es gehoert in den Passwortmanager." },
            new[] { "install_t", "Installieren" },
            new[] { "install_t_text", "Klar? Dann wird installiert: jeder Schritt steht live im Protokoll unten." },
            new[] { "server_starten", "Server nach der Installation starten" },
            new[] { "fertig_t", "Fertig" },
            new[] { "fertig_t_text", "Athenaeum ist installiert. Starte die App ueber das Desktop-Kuerzel oder den Launcher im Ziel-Ordner." },
            new[] { "fertig_knopf", "Fertig" },
            new[] { "log_bereit", "Bereit." },
            new[] { "log_kopiere", "Kopiere {0} ..." },
            new[] { "log_ordner", "Lege Ordner an: {0}" },
            new[] { "log_config", "Schreibe Basis-Config: {0}" },
            new[] { "log_verknuepfung", "Lege Kuerzel an: {0}" },
            new[] { "log_server", "Starte Server: {0} (PID {1})" },
            new[] { "log_fertig", "Installation abgeschlossen." },
            new[] { "fehler_ziel", "Bitte einen Zielpfad waehlen." },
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
        MakeLabel(T("werk_t_text"), 0, 90, Gedaempft);
        MakeButton(T("werk_pruefen"), new Point(0, 100), new Size(200, 30), delegate {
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
            }
        });
    }

    static void Seite4()
    {
        ClearPanel();
        MakeLabel(T("master_t_text"), 0, 180, Gedaempft);
    }

    static void Seite5()
    {
        ClearPanel();
        MakeLabel(T("install_t_text"), 0, 80, Gedaempft);
        var chk = new CheckBox();
        chk.Location = new Point(0, 90);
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

    static void Installiere()
    {
        if (string.IsNullOrEmpty(zielPfad)) { Log("FEHLER: " + T("fehler_ziel")); return; }
        balken.Value = 0;
        int schritte = 6;
        int i = 0;
        string zielAth = Path.Combine(zielPfad, "athenaeum");
        Log(Format("log_ordner", zielAth));
        foreach (string ordner in new[] { zielAth, Path.Combine(zielAth, "daten"), Path.Combine(zielAth, "eingang"), Path.Combine(zielAth, "scripts"), Path.Combine(zielAth, "icons") })
        {
            if (!Directory.Exists(ordner)) Directory.CreateDirectory(ordner);
            i++; balken.Value = 100 * i / schritte;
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
            i++; balken.Value = 100 * i / schritte;
        }
        string config = Path.Combine(zielAth, "daten", "athenaeum.toml");
        if (!File.Exists(config))
        {
            Log(Format("log_config", config));
            File.WriteAllText(config, "port = 8420\r\nbind = \"0.0.0.0\"\r\ndata_dir = \"daten\"\r\n[scan]\r\naktiv = false\r\n", new UTF8Encoding(false));
        }
        i++; balken.Value = 100 * i / schritte;
        string knpfad = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.Desktop), "Athenaeum.lnk");
        Log(Format("log_verknuepfung", knpfad));
        try
        {
            Type wsTyp = Type.GetTypeFromProgID("WScript.Shell");
            dynamic ws = Activator.CreateInstance(wsTyp);
            dynamic lnk = ws.CreateShortcut(knpfad);
            lnk.TargetPath = Path.Combine(zielAth, "app", "athenaeum-app.exe");
            lnk.WorkingDirectory = Path.Combine(zielAth, "app");
            lnk.IconLocation = Path.Combine(zielAth, "icons", "icon.ico");
            lnk.Save();
        }
        catch (Exception e) { Log("  Kuerzel fehlgeschlagen: " + e.Message); }
        i++; balken.Value = 100 * i / schritte;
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
        knZurueck.Enabled = schritt > 0 && schritt < 6;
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
        form.ClientSize = new Size(780, 620);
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
        panInhalt.Size = new Size(740, 300);
        txtLog = new RichTextBox();
        txtLog.Location = new Point(20, 380);
        txtLog.Size = new Size(740, 170);
        txtLog.ReadOnly = true;
        txtLog.BackColor = Color.FromArgb(18, 14, 26);
        txtLog.ForeColor = Hell;
        txtLog.Font = new Font("Consolas", 9);
        txtLog.BorderStyle = BorderStyle.FixedSingle;
        balken = new ProgressBar();
        balken.Location = new Point(20, 556);
        balken.Size = new Size(740, 10);
        knZurueck = new Button();
        knZurueck.Location = new Point(20, 576);
        knZurueck.Size = new Size(120, 32);
        knWeiter = new Button();
        knWeiter.Location = new Point(640, 576);
        knWeiter.Size = new Size(120, 32);
        knAbbrechen = new Button();
        knAbbrechen.Location = new Point(510, 576);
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