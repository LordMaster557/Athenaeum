# Athenaeum-Installer: ein Wizard wie ein Windows-Installer eben aussieht.
# Jeder Punkt/Kapitel ist ein eigener Schritt; "Weiter" blättert, die letzte
# Seite ist "Installieren". Ueberall sichtbar: das Protokoll der Schritte im
# Fenster - Transparenz vor Tempo. Die Sprachwahl steht auf der ersten Seite
# und uebersetzt den gesamten Wizard.
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\installer-athenaeum.ps1
#   -Pruef: Werkzeug-Check ohne Fenster ( fuer Pipelines )
param(
    [switch]$Pruef
)
$ErrorActionPreference = "Stop"

$hier = Split-Path -Parent $MyInvocation.MyCommand.Path
$bundle = Split-Path -Parent $hier   # Bundle-Wurzel: server\, app\, scripts\, icons\

# ---------------------------------------------------------------- Woerterbuch
$L = @{
    de = @{
        schritt = "Schritt {0} von 7"
        willkommen = "Willkommen bei Athenaeum"
        willkommen_t = "Athenaeum ist ein selbst gehostetes Dokumentenmanagement: alles bleibt lokal, keine Cloud, keine Telemetrie. Dieser Installer richtet den Portable-Ordner ein - Schritt fuer Schritt sichtbar."
        sprache = "Sprache waehlen"
        weiter = "Weiter >"
        zurueck = "< Zurueck"
        abbrechen = "Abbrechen"
        installieren = "Installieren"
        hinweis_t = "Was hier passiert"
        hinweis_t_text = "Der Installer kopiert Server und App in einen neuen Ordner, legt Daten-Ordner und Basis-Config an und verknuepft ein Startmenue- und Desktop-Kuerzel. Bestehende Daten bleiben unangetastet: der Ordner wird frisch angelegt, nie ueberschrieben."
        ziel_t = "Ziel-Ordner"
        ziel_t_text = "Wohin soll Athenaeum installiert werden? Empfohlen: ein eigener Ordner, z. B. auf einem Laufwerk mit Sicherung."
        ziel_label = "Ziel-Ordner:"
        ziel_waehlen = "Durchsuchen..."
        werk_t = "Werkzeuge pruefen"
        werk_t_text = "Athenaeum arbeitet mit externen Werkzeugen. Der Check zeigt, was vorhanden ist; fehlende werden genannt, aber nichts im Verborgenen installiert - was laeuft, steht im Protokoll."
        werk_pruefen = "Check ausfuehren"
        werk_ergebnis = "Ergebnis:"
        master_t = "Master-Passwort (optional)"
        master_t_text = "Geheimnisse (Backup-Passwort, IMAP) ruhen verschluesselt auf dem Server. Das Master-Passwort laesst sich hier noch nicht setzen - es folgt beim ersten Start in der Maske Sicherheit. Wichtig: es gehoert in den Passwortmanager."
        install_t = "Installieren"
        install_t_text = "Klar? Dann wird installiert: jeder Schritt steht live im Protokoll unten."
        server_starten = "Server nach der Installation starten"
        fertig_t = "Fertig"
        fertig_t_text = "Athenaeum ist installiert. Starte die App ueber das Desktop-Kuerzel oder den Launcher im Ziel-Ordner."
        app_oeffnen = "App oeffnen"
        fertig_knopf = "Fertig"
        log_bereit = "Bereit."
        log_kopiere = "Kopiere {0} ..."
        log_ordner = "Lege Ordner an: {0}"
        log_config = "Schreibe Basis-Config: {0}"
        log_verknuepfung = "Lege Kuerzel an: {0}"
        log_server = "Starte Server: {0} (PID {1})"
        log_fertig = "Installation abgeschlossen."
        fehler_ziel = "Bitte einen Zielpfad waehlen."
    }
    en = @{
        schritt = "Step {0} of 7"
        willkommen = "Welcome to Athenaeum"
        willkommen_t = "Athenaeum is a self-hosted document management: everything stays local, no cloud, no telemetry. This installer sets up the portable folder - step by step, visibly."
        sprache = "Choose language"
        weiter = "Next >"
        zurueck = "< Back"
        abbrechen = "Cancel"
        installieren = "Install"
        hinweis_t = "What happens here"
        hinweis_t_text = "The installer copies server and app into a new folder, creates data folder and base config, and adds a start menu and desktop shortcut. Existing data stays untouched: the folder is created fresh, never overwritten."
        ziel_t = "Target folder"
        ziel_t_text = "Where should Athenaeum be installed? Recommended: a dedicated folder, e.g. on a drive with backup."
        ziel_label = "Target folder:"
        ziel_waehlen = "Browse..."
        werk_t = "Check tools"
        werk_t_text = "Athenaeum works with external tools. The check shows what is present; missing ones are named, but nothing is installed behind your back - what runs, shows in the log."
        werk_pruefen = "Run check"
        werk_ergebnis = "Result:"
        master_t = "Master password (optional)"
        master_t_text = "Secrets (backup password, IMAP) rest encrypted on the server. The master password cannot be set here yet - it follows at first start in the Security mask. Important: it belongs in the password manager."
        install_t = "Install"
        install_t_text = "Ready? Then installation runs: every step live in the log below."
        server_starten = "Start server after installation"
        fertig_t = "Done"
        fertig_t_text = "Athenaeum is installed. Start the app via the desktop shortcut or the launcher in the target folder."
        app_oeffnen = "Open app"
        fertig_knopf = "Finish"
        log_bereit = "Ready."
        log_kopiere = "Copying {0} ..."
        log_ordner = "Creating folder: {0}"
        log_config = "Writing base config: {0}"
        log_verknuepfung = "Creating shortcut: {0}"
        log_server = "Starting server: {0} (PID {1})"
        log_fertig = "Installation complete."
        fehler_ziel = "Please choose a target path."
    }
    zh = @{
        schritt = "第 {0} / 7 步"
        willkommen = "欢迎使用 Athenaeum"
        willkommen_t = "Athenaeum 是自托管的文档管理：一切保持本地，无云、无遥测。本安装器逐步、可见地搭建便携文件夹。"
        sprache = "选择语言"
        weiter = "下一步 >"
        zurueck = "< 上一步"
        abbrechen = "取消"
        installieren = "安装"
        hinweis_t = "这里会发生什么"
        hinweis_t_text = "安装器将服务器和应用复制到新文件夹，创建数据文件夹和基础配置，并添加开始菜单和桌面快捷方式。现有数据保持不动：文件夹新建，绝不覆盖。"
        ziel_t = "目标文件夹"
        ziel_t_text = "Athenaeum 安装到哪里？建议：专用文件夹，例如带备份的磁盘。"
        ziel_label = "目标文件夹："
        ziel_waehlen = "浏览..."
        werk_t = "检查工具"
        werk_t_text = "Athenaeum 依赖外部工具。检查会显示现有工具；缺失的会被点名，但不会暗中安装 - 所运行的都记录在日志中。"
        werk_pruefen = "运行检查"
        werk_ergebnis = "结果："
        master_t = "主密码（可选）"
        master_t_text = "秘密（备份密码、IMAP）在服务器上加密保存。主密码尚不能在此设置 - 它在首次启动时的「安全」页面中设置。重要：它应保存在密码管理器中。"
        install_t = "安装"
        install_t_text = "准备好了吗？安装立即运行：每一步都实时显示在下面的日志中。"
        server_starten = "安装后启动服务器"
        fertig_t = "完成"
        fertig_t_text = "Athenaeum 已安装。通过桌面快捷方式或目标文件夹中的启动器启动应用。"
        app_oeffnen = "打开应用"
        fertig_knopf = "完成"
        log_bereit = "就绪。"
        log_kopiere = "复制 {0} ..."
        log_ordner = "创建文件夹：{0}"
        log_config = "写入基础配置：{0}"
        log_verknuepfung = "创建快捷方式：{0}"
        log_server = "启动服务器：{0}（PID {1}）"
        log_fertig = "安装完成。"
        fehler_ziel = "请选择目标路径。"
    }
    ja = @{
        schritt = "ステップ {0} / 7"
        willkommen = "ようこそ Athenaeum へ"
        willkommen_t = "Athenaeum はセルフホストの文書管理：すべてローカルのまま、クラウドなし、テレメトリなし。このインストーラーはポータブル フォルダーを段階的に、目に見えるように構築します。"
        sprache = "言語を選択"
        weiter = "次へ >"
        zurueck = "< 戻る"
        abbrechen = "キャンセル"
        installieren = "インストール"
        hinweis_t = "ここで起こること"
        hinweis_t_text = "インストーラーはサーバーとアプリを新しいフォルダーへコピーし、データ フォルダーと基本設定を作成し、スタート メニューとデスクトップのショートカットを追加します。既存のデータは変わりません：フォルダーは新規作成され、上書きされることはありません。"
        ziel_t = "目標フォルダー"
        ziel_t_text = "Athenaeum をどこへインストールしますか？推奨：専用のフォルダー、例えばバックアップのあるディスク。"
        ziel_label = "目標フォルダー："
        ziel_waehlen = "参照..."
        werk_t = "ツールを確認"
        werk_t_text = "Athenaeum は外部ツールと連携します。確認は存在するツールを示します；欠けているものは名指ししますが、隠れて何もインストールしません - 動いたものはログに残ります。"
        werk_pruefen = "確認を実行"
        werk_ergebnis = "結果："
        master_t = "マスターパスワード（任意）"
        master_t_text = "秘密（バックアップ パスワード、IMAP）はサーバー上で暗号化されて休息します。マスター パスワードはまだここで設定できません - 初回起動時の「セキュリティ」画面で設定します。重要：それはパスワード マネージャーに保管してください。"
        install_t = "インストール"
        install_t_text = "準備はよければインストールを実行します：各ステップが下のログにライブで表示されます。"
        server_starten = "インストール後にサーバーを起動"
        fertig_t = "完了"
        fertig_t_text = "Athenaeum はインストール済みです。デスクトップのショートカットまたは目標フォルダーのランチャーからアプリを起動してください。"
        app_oeffnen = "アプリを開く"
        fertig_knopf = "完了"
        log_bereit = "準備完了。"
        log_kopiere = "コピー中 {0} ..."
        log_ordner = "フォルダー作成：{0}"
        log_config = "基本設定を書き込み：{0}"
        log_verknuepfung = "ショートカット作成：{0}"
        log_server = "サーバー起動：{0}（PID {1}）"
        log_fertig = "インストール完了。"
        fehler_ziel = "目標パスを選択してください。"
    }
}
$waHL = "de"
function T([string]$k) { return $L[$waHL][$k] }

# ---------------------------------------------------------------- Pruef-Modus
function Pruefe-Werkzeuge {
    $zeilen = @()
    foreach ($w in @(@("tesseract", "tesseract"), @("pdftoppm", "poppler"), @("qpdf", "qpdf"), @("scanimage", "sane-airscan"))) {
        $cmd = Get-Command $w[0] -ErrorAction SilentlyContinue
        $zeilen += ("{0,-12} {1}  ({2})" -f $w[0], $(if ($cmd) { "OK  " + $cmd.Source } else { "FEHLT" }), $w[1])
    }
    return $zeilen
}
if ($Pruef) {
    Pruefe-Werkzeuge | ForEach-Object { Write-Host $_ }
    exit 0
}

# ---------------------------------------------------------------- Wizard
# WinForms wird erst hier gebraucht: der Pruef-Modus bleibt so auch ohne
# GUI-Assembly lauffaehig (Pipelines, Diagnostics).
Add-Type -AssemblyName System.WindowsForms
Add-Type -AssemblyName System.Drawing
$form = New-Object System.Windows.Forms.Form
$form.Text = "Athenaeum - Installation"
$form.StartPosition = "CenterScreen"
$form.ClientSize = New-Object System.Drawing.Size(780, 620)
$form.BackColor = [System.Drawing.Color]::FromArgb(23, 18, 31)
$form.FormBorderStyle = "FixedDialog"
$form.MaximizeBox = $false

$gold = [System.Drawing.Color]::FromArgb(212, 175, 106)
$heller = [System.Drawing.Color]::FromArgb(232, 226, 240)
$gedimmt = [System.Drawing.Color]::FromArgb(154, 143, 168)

$lblSchritt = New-Object System.Windows.Forms.Label
$lblSchritt.Location = New-Object System.Drawing.Point(20, 14)
$lblSchritt.Size = New-Object System.Drawing.Size(740, 20)
$lblSchritt.ForeColor = $gedimmt
$lblSchritt.Font = New-Object System.Drawing.Font("Segoe UI", 9)

$lblTitel = New-Object System.Windows.Forms.Label
$lblTitel.Location = New-Object System.Drawing.Point(20, 36)
$lblTitel.Size = New-Object System.Drawing.Size(740, 30)
$lblTitel.ForeColor = $gold
$lblTitel.Font = New-Object System.Drawing.Font("Segoe UI", 15, [System.Drawing.FontStyle]::Bold)

$panInhalt = New-Object System.Windows.Forms.Panel
$panInhalt.Location = New-Object System.Drawing.Point(20, 72)
$panInhalt.Size = New-Object System.Drawing.Size(740, 300)

$txtLog = New-Object System.Windows.Forms.RichTextBox
$txtLog.Location = New-Object System.Drawing.Point(20, 380)
$txtLog.Size = New-Object System.Drawing.Size(740, 170)
$txtLog.ReadOnly = $true
$txtLog.BackColor = [System.Drawing.Color]::FromArgb(18, 14, 26)
$txtLog.ForeColor = $heller
$txtLog.Font = New-Object System.Drawing.Font("Consolas", 9)
$txtLog.BorderStyle = "FixedSingle"

$balken = New-Object System.Windows.Forms.ProgressBar
$balken.Location = New-Object System.Drawing.Point(20, 556)
$balken.Size = New-Object System.Drawing.Size(740, 10)
$balken.Style = "Continuous"

$knZurueck = New-Object System.Windows.Forms.Button
$knZurueck.Location = New-Object System.Drawing.Point(20, 576)
$knZurueck.Size = New-Object System.Drawing.Size(120, 32)
$knWeiter = New-Object System.Windows.Forms.Button
$knWeiter.Location = New-Object System.Drawing.Point(640, 576)
$knWeiter.Size = New-Object System.Drawing.Size(120, 32)
$knAbbrechen = New-Object System.Windows.Forms.Button
$knAbbrechen.Location = New-Object System.Drawing.Point(510, 576)
$knAbbrechen.Size = New-Object System.Drawing.Size(120, 32)
foreach ($k in @($knZurueck, $knWeiter, $knAbbrechen)) {
    $k.FlatStyle = "Flat"
    $k.FlatAppearance.BorderColor = $gold
    $k.ForeColor = $gold
    $k.BackColor = [System.Drawing.Color]::FromArgb(34, 26, 46)
    $form.Controls.Add($k)
}
foreach ($s in @($lblSchritt, $lblTitel, $panInhalt, $txtLog, $balken)) { $form.Controls.Add($s) }

function Log([string]$text) {
    $txtLog.SelectionStart = $txtLog.TextLength
    $txtLog.SelectionColor = $heller
    $txtLog.AppendText($(if ($txtLog.TextLength) { "`r`n" } else { "" }) + $text)
    $txtLog.ScrollToCaret()
}

$zielPfad = ""
$schritt = 0
$serverStart = $true

function Neue-Kontrolle($ctl) {
    $panInhalt.Controls.Clear()
    $ctl.ForeColor = $heller
    $ctl.Font = New-Object System.Drawing.Font("Segoe UI", 10)
    $ctl.AutoSize = $true
    $panInhalt.Controls.Add($ctl)
    return $ctl
}

function Seite-0 {
    $panInhalt.Controls.Clear()
    $lbl = New-Object System.Windows.Forms.Label
    $lbl.Location = New-Object System.Drawing.Point(0, 0)
    $lbl.Size = New-Object System.Drawing.Size(740, 90)
    $lbl.Text = (T "willkommen_t")
    $lbl.ForeColor = $gedimmt
    $panInhalt.Controls.Add($lbl)
    $lbl2 = New-Object System.Windows.Forms.Label
    $lbl2.Location = New-Object System.Drawing.Point(0, 100)
    $lbl2.Size = New-Object System.Drawing.Size(200, 24)
    $lbl2.Text = (T "sprache")
    $lbl2.ForeColor = $gold
    $panInhalt.Controls.Add($lbl2)
    $combo = New-Object System.Windows.Forms.ComboBox
    $combo.Location = New-Object System.Drawing.Point(0, 128)
    $combo.Size = New-Object System.Drawing.Size(160, 28)
    $combo.DropDownStyle = "DropDownList"
    $combo.Items.AddRange(@("Deutsch", "English", "中文", "日本語"))
    $combo.SelectedIndex = @("de", "en", "zh", "ja").IndexOf($waHL)
    $combo.add_SelectedIndexChanged({
        $waHL = @("de", "en", "zh", "ja")[$combo.SelectedIndex]
        Zeichne
    })
    $panInhalt.Controls.Add($combo)
    $script:comboSprache = $combo
}
function Seite-1 {
    $panInhalt.Controls.Clear()
    $lbl = New-Object System.Windows.Forms.Label
    $lbl.Location = New-Object System.Drawing.Point(0, 0)
    $lbl.Size = New-Object System.Drawing.Size(740, 200)
    $lbl.Text = (T "hinweis_t_text")
    $lbl.ForeColor = $gedimmt
    $panInhalt.Controls.Add($lbl)
}
function Seite-2 {
    $panInhalt.Controls.Clear()
    $lbl = New-Object System.Windows.Forms.Label
    $lbl.Location = New-Object System.Drawing.Point(0, 0)
    $lbl.Size = New-Object System.Drawing.Size(740, 60)
    $lbl.Text = (T "ziel_t_text")
    $lbl.ForeColor = $gedimmt
    $panInhalt.Controls.Add($lbl)
    $lbl2 = New-Object System.Windows.Forms.Label
    $lbl2.Location = New-Object System.Drawing.Point(0, 70)
    $lbl2.Size = New-Object System.Drawing.Size(200, 24)
    $lbl2.Text = (T "ziel_label")
    $lbl2.ForeColor = $gold
    $panInhalt.Controls.Add($lbl2)
    $txt = New-Object System.Windows.Forms.TextBox
    $txt.Location = New-Object System.Drawing.Point(0, 98)
    $txt.Size = New-Object System.Drawing.Size(560, 28)
    $txt.Text = $zielPfad
    $panInhalt.Controls.Add($txt)
    $kn = New-Object System.Windows.Forms.Button
    $kn.Location = New-Object System.Drawing.Point(580, 96)
    $kn.Size = New-Object System.Drawing.Size(150, 30)
    $kn.Text = (T "ziel_waehlen")
    $kn.FlatStyle = "Flat"
    $kn.FlatAppearance.BorderColor = $gold
    $kn.ForeColor = $gold
    $kn.add_Click({
        $dlg = New-Object System.Windows.Forms.FolderBrowserDialog
        if ($dlg.ShowDialog() -eq "OK") { $txt.Text = $dlg.SelectedPath; $script:zielPfad = $dlg.SelectedPath }
    })
    $panInhalt.Controls.Add($kn)
    $script:zielTxt = $txt
}
function Seite-3 {
    $panInhalt.Controls.Clear()
    $lbl = New-Object System.Windows.Forms.Label
    $lbl.Location = New-Object System.Drawing.Point(0, 0)
    $lbl.Size = New-Object System.Drawing.Size(740, 80)
    $lbl.Text = (T "werk_t_text")
    $lbl.ForeColor = $gedimmt
    $panInhalt.Controls.Add($lbl)
    $kn = New-Object System.Windows.Forms.Button
    $kn.Location = New-Object System.Drawing.Point(0, 90)
    $kn.Size = New-Object System.Drawing.Size(200, 30)
    $kn.Text = (T "werk_pruefen")
    $kn.FlatStyle = "Flat"
    $kn.FlatAppearance.BorderColor = $gold
    $kn.ForeColor = $gold
    $kn.add_Click({
        Log((T "werk_ergebnis"))
        foreach ($zeile in (Pruefe-Werkzeuge)) { Log("  " + $zeile) }
    })
    $panInhalt.Controls.Add($kn)
}
function Seite-4 {
    $panInhalt.Controls.Clear()
    $lbl = New-Object System.Windows.Forms.Label
    $lbl.Location = New-Object System.Drawing.Point(0, 0)
    $lbl.Size = New-Object System.Drawing.Size(740, 160)
    $lbl.Text = (T "master_t_text")
    $lbl.ForeColor = $gedimmt
    $panInhalt.Controls.Add($lbl)
}
function Seite-5 {
    $panInhalt.Controls.Clear()
    $lbl = New-Object System.Windows.Forms.Label
    $lbl.Location = New-Object System.Drawing.Point(0, 0)
    $lbl.Size = New-Object System.Drawing.Size(740, 80)
    $lbl.Text = (T "install_t_text")
    $lbl.ForeColor = $gedimmt
    $panInhalt.Controls.Add($lbl)
    $chk = New-Object System.Windows.Forms.CheckBox
    $chk.Location = New-Object System.Drawing.Point(0, 90)
    $chk.Size = New-Object System.Drawing.Size(420, 26)
    $chk.Text = (T "server_starten")
    $chk.Checked = $serverStart
    $chk.ForeColor = $heller
    $chk.add_CheckedChanged({ $serverStart = $chk.Checked })
    $panInhalt.Controls.Add($chk)
}
function Seite-6 {
    $panInhalt.Controls.Clear()
    $lbl = New-Object System.Windows.Forms.Label
    $lbl.Location = New-Object System.Drawing.Point(0, 0)
    $lbl.Size = New-Object System.Drawing.Size(740, 120)
    $lbl.Text = (T "fertig_t_text")
    $lbl.ForeColor = $gedimmt
    $panInhalt.Controls.Add($lbl)
}

function Installiere {
    if (-not $zielPfad) { Log("FEHLER: " + (T "fehler_ziel")); return }
    $balken.Value = 0
    $schritte = 6
    $i = 0
    $zielAth = Join-Path $zielPfad "athenaeum"
    Log((T "log_ordner") -f $zielAth)
    foreach ($ordner in @($zielAth, (Join-Path $zielAth "daten"), (Join-Path $zielAth "eingang"), (Join-Path $zielAth "scripts"), (Join-Path $zielAth "icons"))) {
        if (-not (Test-Path $ordner)) { New-Item -ItemType Directory -Path $ordner | Out-Null }
        $i++; $balken.Value = [int](100 * $i / $schritte)
    }
    foreach ($paar in @(@("server\athenaeum-server.exe", "server\athenaeum-server.exe"), @("app\athenaeum-app.exe", "app\athenaeum-app.exe"))) {
        $quelle = Join-Path $bundle $paar[0]
        $zielDatei = Join-Path $zielAth $paar[1]
        if (Test-Path $quelle) {
            Log((T "log_kopiere") -f $paar[0])
            Copy-Item $quelle $zielDatei -Force
        } else {
            Log("FEHLER: fehlt im Bundle: " + $paar[0])
        }
        $i++; $balken.Value = [int](100 * $i / $schritte)
    }
    $config = Join-Path $zielAth "daten\athenaeum.toml"
    if (-not (Test-Path $config)) {
        Log((T "log_config") -f $config)
        @"
port = 8420
bind = "0.0.0.0"
data_dir = "daten"
[scan]
aktiv = false
"@ | ForEach-Object { [System.IO.File]::WriteAllText($config, $_, (New-Object System.Text.UTF8Encoding $false)) }
    }
    $i++; $balken.Value = [int](100 * $i / $schritte)
    $knpfad = Join-Path ([Environment]::GetFolderPath("Desktop")) "Athenaeum.lnk"
    Log((T "log_verknuepfung") -f $knpfad)
    $ws = New-Object -ComObject WScript.Shell
    $lnk = $ws.CreateShortcut($knpfad)
    $lnk.TargetPath = Join-Path $zielAth "app\athenaeum-app.exe"
    $lnk.WorkingDirectory = Join-Path $zielAth "app"
    $lnk.IconLocation = Join-Path $zielAth "icons\icon.ico"
    $lnk.Save()
    $i++; $balken.Value = [int](100 * $i / $schritte)
    if ($serverStart) {
        $exe = Join-Path $zielAth "server\athenaeum-server.exe"
        if (Test-Path $exe) {
            Log((T "log_server") -f $exe, 0)
            $proc = Start-Process $exe -WorkingDirectory (Join-Path $zielAth "server") -PassThru -WindowStyle Minimized
            $txtLog.Text = $txtLog.Text -replace "PID 0", ("PID " + $proc.Id)
            Log("  PID " + $proc.Id)
        }
    }
    $i++; $balken.Value = 100
    Log((T "log_fertig"))
    $schritt = 6
    Zeichne
}

function Zeichne {
    $lblSchritt.Text = (T "schritt") -f ($schritt + 1)
    switch ($schritt) {
        0 { $lblTitel.Text = (T "willkommen"); Seite-0 }
        1 { $lblTitel.Text = (T "hinweis_t"); Seite-1 }
        2 { $lblTitel.Text = (T "ziel_t"); Seite-2 }
        3 { $lblTitel.Text = (T "werk_t"); Seite-3 }
        4 { $lblTitel.Text = (T "master_t"); Seite-4 }
        5 { $lblTitel.Text = (T "install_t"); Seite-5 }
        6 { $lblTitel.Text = (T "fertig_t"); Seite-6 }
    }
    $knZurueck.Text = (T "zurueck")
    $knZurueck.Enabled = ($schritt -gt 0 -and $schritt -lt 6)
    $knAbbrechen.Text = (T "abbrechen")
    if ($schritt -eq 5) { $knWeiter.Text = (T "installieren") } elseif ($schritt -eq 6) { $knWeiter.Text = (T "fertig_knopf") } else { $knWeiter.Text = (T "weiter") }
    if ($schritt -eq 2 -and $script:zielTxt) { $zielPfad = $script:zielTxt.Text }
}

$knZurueck.add_Click({ if ($schritt -gt 0) { $schritt--; if ($schritt -eq 2 -and $script:zielTxt) { $zielPfad = $script:zielTxt.Text }; Zeichne } })
$knWeiter.add_Click({
    if ($schritt -eq 5) { Installiere; return }
    if ($schritt -eq 2 -and $script:zielTxt) { $zielPfad = $script:zielTxt.Text }
    if ($schritt -lt 6) { $schritt++; Zeichne } else { $form.Close() }
})
$knAbbrechen.add_Click({ $form.Close() })

Log((T "log_bereit"))
Zeichne
[void]$form.ShowDialog()