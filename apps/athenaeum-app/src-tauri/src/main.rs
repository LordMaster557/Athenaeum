// Athenaeum-App (Tauri, Stand 20.12.2026):
// - Fenster in derselben Designsprache; die Oberflaeche laeuft als WebView
//   gegen den Server (dieselbe index.html, UI-Vertrag §6).
// - Menueband oben: Oberflaeche neu laden, Konfiguration (Drucker/Scanner,
//   Postfaecher, G-Mail) und Hilfe inkl. Dokus.
// - Der Thunderbird-Runner (Crate athenaeum-runner) lebt im Prozess und
//   traegt den Ein-Knopf-Vertrag; nicht erreichbare Server werden alle
//   30 s erneut versucht.
// Immer ohne Konsolen-Fenster (auch im Debug-Build): der Nutzer sieht am
// Ende nur das App-Fenster; Lauefe laufen nach %APPDATA%\Athenaeum\app.log.
#![windows_subsystem = "windows"]

use tauri::menu::{Menu, MenuItem, Submenu};

/// Konfigurationsfenster fuer eine Server-Seite: die Maske liegt auf dem
/// Server (gleiche Origin wie die API), damit Formulare ohne CORS speichern.
/// Ein offenes Fenster mit abweichender Sprach-URL schliessen: sonst bliebe
/// beim Sprachwechsel das alte Fenster mit der alten URL stehen (die Wiederverwendung
/// per Label fuehrte sonst direkt in die Vergangenheit).
fn fenster_bei_sprachwechsel_schliessen(app: &AppHandle, label: &str, sprache: &str) {
    if let Some(w) = app.get_webview_window(label) {
        let url_alt = w.url().map(|u| u.to_string()).unwrap_or_default();
        if !url_alt.contains(&format!("lang={sprache}")) {
            let _ = w.close();
        }
    }
}

/// Die aktuell gemeldete Sprache aus dem Zustand (die Flaggen melden sie
/// ueber die Shell); ein zentraler Lookup, damit alle Fenster gleich lesen.
fn aktuelle_sprache(app: &AppHandle) -> String {
    app.state::<std::sync::Mutex<String>>()
        .lock()
        .map(|z| z.clone())
        .unwrap_or_else(|_| "de".to_string())
}

/// Fenstertitel in der aktuellen Sprache: die Masken folgen den Flaggen,
/// damit auch die Titelzeile nicht die eine Sprache fuer alle ist.
fn titel_fuer(app: &AppHandle, basis: &str) -> String {
    let sprache = aktuelle_sprache(app);
    let (prefix, hilfe_titel) = match sprache.as_str() {
        "en" => ("Configuration · ", "Help & Docs"),
        "zh" => ("配置 · ", "帮助与文档"),
        "ja" => ("設定 · ", "ヘルプとドキュメント"),
        _ => ("Konfiguration · ", "Hilfe & Dokus"),
    };
    if basis == "hilfe" {
        return hilfe_titel.to_string();
    }
    let stueck = match (sprache.as_str(), basis) {
        ("en", "backup") => "Backup & Restore",
        ("zh", "backup") => "备份与恢复",
        ("ja", "backup") => "バックアップと復元",
        ("en", "migration") => "Migration",
        ("zh", "migration") => "迁移",
        ("ja", "migration") => "移行",
        ("en", "sicherheit") => "Security",
        ("zh", "sicherheit") => "安全",
        ("ja", "sicherheit") => "セキュリティ",
        ("en", "printer") => "Printer/Scanner",
        ("zh", "printer") => "打印机/扫描仪",
        ("ja", "printer") => "プリンター/スキャナー",
        ("en", "mail") => "Mailboxes",
        ("zh", "mail") => "邮箱",
        ("ja", "mail") => "メールボックス",
        ("en", "pfade") => "Database",
        ("zh", "pfade") => "数据库",
        ("ja", "pfade") => "データベース",
        _ => match basis {
            "backup" => "Backup & Wiederherstellung",
            "migration" => "Migration",
            "sicherheit" => "Sicherheit",
            "printer" => "Drucker/Scanner",
            "mail" => "Postfächer",
            "pfade" => "Datenbank",
            _ => "Athenaeum",
        },
    };
    format!("{prefix}{stueck}")
}

/// App-eigene Seite (Backup, Migration, Sicherheit) in der aktuellen
/// Sprache oeffnen: die Sprache wandert als URL-Parameter mit (Cookies
/// zwischen WebView-Fenstern sind nicht immer verlaesslich), ein altes
/// Fenster mit abweichender Sprach-URL wird vorher geschlossen.
fn oeffne_app_seite(app: &AppHandle, label: &str, datei: &str) {
    let sprache = aktuelle_sprache(app);
    fenster_bei_sprachwechsel_schliessen(app, label, &sprache);
    let titel = titel_fuer(app, datei.trim_end_matches(".html"));
    seite_oeffnen(
        app,
        label,
        WebviewUrl::App(format!("{datei}?lang={sprache}").into()),
        &titel,
    );
}

fn seite_server(app: &AppHandle, label: &str, seite: &str) {
    // Die Sprache wandert explizit mit in die URL (Cookies sind zwischen
    // WebView-Fenstern nicht immer geteilt); die Seite uebersetzt sich
    // selbst ueber das gemeinsame Wörterbuch i18n-konfig.js.
    let sprache = aktuelle_sprache(app);
    fenster_bei_sprachwechsel_schliessen(app, label, &sprache);
    let titel = titel_fuer(app, seite);
    let url = url_mit_token(&format!(
        "{}/config/{seite}.html?lang={}",
        server_url(),
        sprache
    ));
    match url.parse::<tauri::Url>() {
        Ok(z) => seite_oeffnen(app, label, tauri::WebviewUrl::External(z), &titel),
        Err(_) => logzeile(&format!("Konfigurations-URL unbrauchbar: {url}")),
    }
}

// ---------------------------------------------------------------------------
// Bruecken-Kommandos: die App spricht den Server (Proxy) und den eigenen
// Rechner (Ordner, Sicherungen, Jobs) – damit die Backup-Maske dort klickt,
// wo die Dateien liegen.
// ---------------------------------------------------------------------------

/// Pfad zu einem Repo-Skript (build-time bekannt, dev-tauglich).
fn skript_pfad(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .join("scripts")
        .join(name)
}

/// Proxy gegen den Server: die lokale Seite bleibt herkunftsneutral.
#[tauri::command]
async fn api_anfrage(methode: String, pfad: String, body: Option<String>) -> Result<String, String> {
    let url = format!("{}{}", server_url(), pfad);
    let client = reqwest::Client::new();
    let anfrage = match methode.as_str() {
        "GET" => client.get(&url),
        _ => client.post(&url),
    };
    let anfrage = match body {
        Some(b) => anfrage
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(b),
        None => anfrage,
    };
    // Feedback-Paket 1: der Proxy traegt das Token, wenn der Server
    // welche verlangt.
    let token = app_token();
    let anfrage = if token.is_empty() {
        anfrage
    } else {
        anfrage.header("x-athenaeum-token", token)
    };
    let antwort = anfrage.send().await.map_err(|e| e.to_string())?;
    antwort.text().await.map_err(|e| e.to_string())
}

/// Ordnerliste des eigenen Rechners fuer die Pfadauswahl.
#[tauri::command]
fn pc_ordner_lesen(pfad: String) -> Result<Vec<String>, String> {
    let p = std::path::Path::new(&pfad);
    if !p.is_dir() {
        return Err(format!("Ordner nicht gefunden: {pfad}"));
    }
    let mut ordner: Vec<String> = std::fs::read_dir(p)
        .map_err(|e| e.to_string())?
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .collect();
    ordner.sort();
    Ok(ordner)
}

/// Vorhandene Sicherungen im Ziel-Ordner (neueste zuerst).
#[tauri::command]
fn backups_listen(ziel: String) -> Result<Vec<serde_json::Value>, String> {
    let p = std::path::Path::new(&ziel);
    if !p.is_dir() {
        return Err(format!("Ziel-Ordner nicht gefunden: {ziel}"));
    }
    let mut liste = Vec::new();
    for eintrag in std::fs::read_dir(p).map_err(|e| e.to_string())?.flatten() {
        let name = eintrag.file_name().to_string_lossy().to_string();
        if !name.starts_with("athenaeum-") || name.ends_with(".sha256") {
            continue;
        }
        let meta = eintrag.metadata().map_err(|e| e.to_string())?;
        let geaendert = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        liste.push(serde_json::json!({
            "name": name,
            "groesse": meta.len(),
            "geaendert": geaendert,
        }));
    }
    liste.sort_by(|a, b| {
        b["name"]
            .as_str()
            .unwrap_or("")
            .cmp(a["name"].as_str().unwrap_or(""))
            .reverse()
    });
    Ok(liste)
}

/// PowerShell-Aufruf ohne Konsolen-Fenster (CREATE_NO_WINDOW); tokio's
/// Command bringt creation_flags auf Windows selbst mit.
#[cfg(windows)]
fn ohne_konsole(cmd: &mut tokio::process::Command) {
    cmd.creation_flags(0x0800_0000);
}
#[cfg(not(windows))]
fn ohne_konsole(_cmd: &mut tokio::process::Command) {}

/// Den Sicherungslauf jetzt ausfuehren (wie der Task-Planer, nur auf Knopf).
#[tauri::command]
async fn sync_jetzt() -> Result<String, String> {
    let mut cmd = tokio::process::Command::new("powershell.exe");
    cmd.args([
        "-NoProfile",
        "-ExecutionPolicy",
        "Bypass",
        "-File",
        skript_pfad("backup-sync.ps1").to_str().unwrap_or(""),
    ]);
    ohne_konsole(&mut cmd);
    let ausgabe = cmd.output().await.map_err(|e| e.to_string())?;
    Ok(format!(
        "{}{}",
        String::from_utf8_lossy(&ausgabe.stdout),
        String::from_utf8_lossy(&ausgabe.stderr)
    ))
}

/// Fortschritts-Zustand fuer die Lauefe: die Seiten zeichnen daraus Balken,
/// Prozent und Restzeit, waehrend der Skript-Prozess laeuft.
#[derive(Clone, Default, serde::Serialize)]
struct Fortschritt {
    lauf: String,
    phase: String,
    geladen: u64,
    gesamt: u64,
}

/// Skript-Lauf mit Stromauswertung: "PROGRESS <bytes> <gesamt>"-Zeilen
/// pflegen den Zustand, sonstige Zeilen werden Phase und Ausgabe.
async fn ps_stromlauf(
    cmd: &mut tokio::process::Command,
    zustand: &std::sync::Mutex<Fortschritt>,
) -> Result<String, String> {
    cmd.stdout(std::process::Stdio::piped());
    cmd.stderr(std::process::Stdio::piped());
    let mut kind = cmd.spawn().map_err(|e| e.to_string())?;
    let stdout = kind.stdout.take().expect("piped stdout");
    let stderr = kind.stderr.take().expect("piped stderr");
    let mut zeilen = tokio::io::BufReader::new(stdout);
    let mut fehler_strom = tokio::io::BufReader::new(stderr);
    let mut ausgabe = String::new();
    let mut line = String::new();
    loop {
        line.clear();
        match tokio::io::AsyncBufReadExt::read_line(&mut zeilen, &mut line).await {
            Ok(0) => break,
            Ok(_) => {
                let text = line.trim().to_string();
                if text.starts_with("PROGRESS ") {
                    let teile: Vec<&str> = text.split_whitespace().collect();
                    if teile.len() == 3 {
                        let mut zustand = zustand.lock().unwrap();
                        zustand.geladen = teile[1].parse().unwrap_or(0);
                        zustand.gesamt = teile[2].parse().unwrap_or(0);
                    }
                } else if !text.is_empty() {
                    let mut zustand = zustand.lock().unwrap();
                    zustand.phase = text.clone();
                    ausgabe.push_str(&text);
                    ausgabe.push('\n');
                }
            }
            Err(_) => break,
        }
    }
    let mut fehler_text = String::new();
    let _ = tokio::io::AsyncReadExt::read_to_string(&mut fehler_strom, &mut fehler_text).await;
    let status = kind.wait().await.map_err(|e| e.to_string())?;
    {
        let mut zustand = zustand.lock().unwrap();
        zustand.lauf = String::new();
        zustand.phase = String::new();
    }
    if !status.success() {
        return Err(format!("{}{}", ausgabe, fehler_text));
    }
    Ok(format!("{}{}", ausgabe, fehler_text))
}

/// Aktueller Fortschritt fuer die Seiten (Poll alle 400 ms).
#[tauri::command]
fn fortschritt_holen(zustand: tauri::State<'_, std::sync::Mutex<Fortschritt>>) -> Fortschritt {
    zustand.lock().unwrap().clone()
}

/// Master-Passwort in den DPAPI-Anmeldespeicher dieses Rechners legen
/// (fuer den Sicherungs-Job). Das Passwort kommt per Stand-in und nicht als
/// Argument – die Process-Liste darf es nicht lesen.
#[tauri::command]
async fn master_hinterlegen(passwort: String) -> Result<String, String> {
    if passwort.chars().count() < 8 {
        return Err("Master-Passwort mindestens 8 Zeichen".to_string());
    }
    let ps = "$in = [Console]::In.ReadToEnd().TrimEnd(); Add-Type -AssemblyName System.Security; $ordner = Join-Path $env:APPDATA 'Athenaeum'; if (-not (Test-Path $ordner)) { New-Item -ItemType Directory -Path $ordner -Force | Out-Null }; $blob = [System.Security.Cryptography.ProtectedData]::Protect([System.Text.Encoding]::UTF8.GetBytes($in), $null, [System.Security.Cryptography.DataProtectionScope]::CurrentUser); [System.IO.File]::WriteAllBytes((Join-Path $ordner 'master.bin'), $blob); Write-Output 'ok'";
    let mut cmd = tokio::process::Command::new("powershell.exe");
    cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", ps]);
    cmd.stdin(std::process::Stdio::piped());
    ohne_konsole(&mut cmd);
    let mut kind = cmd.spawn().map_err(|e| e.to_string())?;
    use tokio::io::AsyncWriteExt;
    kind.stdin
        .as_mut()
        .ok_or("kein Stand-in")?
        .write_all(passwort.as_bytes())
        .await
        .map_err(|e| e.to_string())?;
    let ausgabe = kind.wait_with_output().await.map_err(|e| e.to_string())?;
    Ok(format!(
        "{}{}",
        String::from_utf8_lossy(&ausgabe.stdout),
        String::from_utf8_lossy(&ausgabe.stderr)
    ))
}

/// Server-URL fuer die Seiten: die Hilfe bettet die Doku-HTML-Seiten des
/// Servers ein, damit Dokus lebendig bleiben.
#[tauri::command]
fn server_url_holen() -> String {
    server_url()
}

/// Adresse im Standard-Programm des Betriebssystems oeffnen: die Server-UI
/// laeuft in der App im iframe ohne IPC und funkt zur Shell; nur http(s),
/// damit die Shell kein willkuerliches Kommando wird.
#[tauri::command]
fn oeffne_url(url: String) -> Result<(), String> {
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err("Nur http- und https-Adressen".to_string());
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut cmd = std::process::Command::new("cmd");
        cmd.args(["/C", "start", "", &url]);
        cmd.creation_flags(0x0800_0000);
        cmd.spawn().map_err(|e| e.to_string())?;
    }
    #[cfg(not(windows))]
    {
        let programm = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
        std::process::Command::new(programm)
            .arg(&url)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}



/// Dienst auf diesem Rechner stoppen/starten: der Import braucht freie
/// Dateien im Daten-Ordner; laeuft hier kein Dienst, sagt die App das klar.
#[tauri::command]
async fn dienst_umschalten(aktion: String) -> Result<String, String> {
    if aktion != "Stop-Service" && aktion != "Start-Service" {
        return Err("Unbekannte Aktion".to_string());
    }
    let befehl = format!(
        "if (-not (Get-Service -Name athenaeum -ErrorAction SilentlyContinue)) {{ Write-Output 'Auf diesem Rechner ist kein Athenaeum-Dienst installiert – es ist nichts zu stoppen. (Die App selbst bleibt offen.)' }} else {{ {aktion} -Service athenaeum; Write-Output 'Athenaeum-Dienst: {aktion} erledigt.' }}"
    );
    let mut cmd = tokio::process::Command::new("powershell.exe");
    cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &befehl]);
    ohne_konsole(&mut cmd);
    let ausgabe = cmd.output().await.map_err(|e| e.to_string())?;
    Ok(format!(
        "{}{}",
        String::from_utf8_lossy(&ausgabe.stdout),
        String::from_utf8_lossy(&ausgabe.stderr)
    ))
}

/// Migrations-Buendel exportieren: Archiv vom Server holen und mit dem
/// einmaligen Passwort verschluesseln ablegen.
#[tauri::command]
async fn migration_export(
    ziel: String,
    passwort: String,
    zustand: tauri::State<'_, std::sync::Mutex<Fortschritt>>,
) -> Result<String, String> {
    if passwort.len() < 8 {
        return Err("Bitte ein Passwort mit mindestens 8 Zeichen waehlen".to_string());
    }
    {
        let mut zustand = zustand.lock().unwrap();
        zustand.lauf = "export".to_string();
        zustand.phase = "Laueft…".to_string();
        zustand.geladen = 0;
        zustand.gesamt = 0;
    }
    let mut cmd = tokio::process::Command::new("powershell.exe");
    cmd.args([
        "-NoProfile",
        "-ExecutionPolicy",
        "Bypass",
        "-File",
        skript_pfad("migration-export.ps1").to_str().unwrap_or(""),
        "-Ziel",
        &ziel,
        "-Passwort",
        &passwort,
    ]);
    ohne_konsole(&mut cmd);
    ps_stromlauf(&mut cmd, &zustand).await
}

/// Migrations-Buendel importieren: MAC und Hash pruefen, in frischen
/// Daten-Ordner entpacken.
#[tauri::command]
async fn migration_import(
    buendel: String,
    ziel: String,
    passwort: String,
    zustand: tauri::State<'_, std::sync::Mutex<Fortschritt>>,
) -> Result<String, String> {
    {
        let mut zustand = zustand.lock().unwrap();
        zustand.lauf = "import".to_string();
        zustand.phase = "Laueft…".to_string();
        zustand.geladen = 0;
        zustand.gesamt = 0;
    }
    let mut cmd = tokio::process::Command::new("powershell.exe");
    cmd.args([
        "-NoProfile",
        "-ExecutionPolicy",
        "Bypass",
        "-File",
        skript_pfad("migration-import.ps1").to_str().unwrap_or(""),
        "-Buendel",
        &buendel,
        "-Ziel",
        &ziel,
        "-Passwort",
        &passwort,
    ]);
    ohne_konsole(&mut cmd);
    ps_stromlauf(&mut cmd, &zustand).await
}

/// Eine Sicherung wiederherstellen: Skript prueft MAC und Hash und entpackt.
#[tauri::command]
async fn wiederherstellen(
    datei: String,
    ziel: String,
    passwort: Option<String>,
) -> Result<String, String> {
    let mut cmd = tokio::process::Command::new("powershell.exe");
    cmd.args([
        "-NoProfile",
        "-ExecutionPolicy",
        "Bypass",
        "-File",
        skript_pfad("backup-restore.ps1").to_str().unwrap_or(""),
        "-Datei",
        &datei,
        "-Ziel",
        &ziel,
    ]);
    if let Some(p) = passwort {
        cmd.arg("-Passwort").arg(p);
    }
    ohne_konsole(&mut cmd);
    let ausgabe = cmd.output().await.map_err(|e| e.to_string())?;
    Ok(format!(
        "{}{}",
        String::from_utf8_lossy(&ausgabe.stdout),
        String::from_utf8_lossy(&ausgabe.stderr)
    ))
}

/// Eine Zeile ins App-Log (Prozess-Log statt Konsolen-Fenster).
fn logzeile(what: &str) {
    let Some(appdata) = std::env::var("APPDATA").ok() else {
        return;
    };
    let ordner = std::path::Path::new(&appdata).join("Athenaeum");
    if std::fs::create_dir_all(&ordner).is_err() {
        return;
    }
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(ordner.join("app.log"))
    {
        let _ = writeln!(f, "{} {}", chrono_stempel(), what);
    }
}

/// Zeitstempel ohne externe Crate: Sekunden seit Epoch als grobe Marke.
fn chrono_stempel() -> String {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs().to_string())
        .unwrap_or_else(|_| "?".to_string())
}
// get_webview_window und Co. wohnen im Manager-Trait (Tauri v2).
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

/// API-Token aus der App-Config (%APPDATA%\Athenaeum\app.toml, Zeile
/// `api_token = "…"`); leer = Server-Auth aus.
fn app_token() -> String {
    let pfad = std::env::var("APPDATA").ok().map(|a| {
        std::path::Path::new(&a)
            .join("Athenaeum")
            .join("app.toml")
    });
    pfad
        .as_deref()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| {
            t.lines().find_map(|z| {
                z.trim_start_matches('\u{FEFF}')
                    .strip_prefix("api_token")
                    .and_then(|r| r.split('=').nth(1))
                    .map(|v| v.trim().trim_matches('"').to_string())
            })
        })
        .unwrap_or_default()
}

/// Server-URL mit Token-Parameter: fuer Seiten, die ohne den IPC-Proxy
/// direkt fetchen (Konfigurations-Fenster, Browser-UI).
fn url_mit_token(basis: &str) -> String {
    let token = app_token();
    if token.is_empty() {
        return basis.to_string();
    }
    if basis.contains('?') {
        format!("{}&token={}", basis, token)
    } else {
        format!("{}?token={}", basis, token)
    }
}

/// Server-URL aus der App-Config (%APPDATA%\Athenaeum\app.toml,
/// Zeile `server_url = "http://…"`), sonst der Pi-Standard.
fn server_url() -> String {
    let pfad = std::env::var("APPDATA").ok().map(|a| {
        std::path::Path::new(&a)
            .join("Athenaeum")
            .join("app.toml")
    });
    pfad
        .as_deref()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| {
            t.lines().find_map(|z| {
                // BOM-Toleranz: Windows-Werkzeuge stellen der Config
                // bisweise ein BOM voran, dann greift der PrÃ¤fix
                // sonst nicht.
                z.trim_start_matches('\u{FEFF}')
                    .strip_prefix("server_url")
                    .and_then(|r| r.split('=').nth(1))
                    .map(|v| v.trim().trim_matches('"').to_string())
            })
        })
        .filter(|v| !v.is_empty())
        .or_else(|| {
            // Layout-Fallback: steht ein Server direkt neben der App
            // (installierte Instanz oder Portable), dann ist der lokale
            // Server gemeint - nicht der Pi.
            let exe = std::env::current_exe().ok()?;
            let neben = exe.parent()?.parent()?.join("server").join("athenaeum-server.exe");
            if neben.exists() {
                Some("http://127.0.0.1:8420".to_string())
            } else {
                None
            }
        })
        .unwrap_or_else(|| "http://127.0.0.1:8420".to_string())
}

/// Die Sprachwahl des Portable-Launchers (sprache.txt im Bundle-Wurzel-
/// verzeichnis, eine Zeile mit de/en/zh/ja). Ausserhalb des Portable-
/// Ordners gibt es die Datei nicht und die Wahl bleibt der Cookie-
/// Steuerung ueberlassen.
fn portable_sprache() -> Option<String> {
    let exe = std::env::current_exe().ok()?;
    let wurzel = exe.parent()?.parent()?;
    let text = std::fs::read_to_string(wurzel.join("sprache.txt")).ok()?;
    let sprache = text.trim().to_string();
    if ["de", "en", "zh", "ja"].contains(&sprache.as_str()) {
        Some(sprache)
    } else {
        None
    }
}

/// Ein Fenster holen oder erzeugen (doppelte Fenster werden nur nach vorn
/// geholt); die URL waehlt der Aufrufer (lokale Seite oder Server-Seite).
fn seite_oeffnen(app: &AppHandle, label: &str, url: WebviewUrl, titel: &str) {
    if let Some(w) = app.get_webview_window(label) {
        let _ = w.set_focus();
        return;
    }
    if let Ok(w) = WebviewWindowBuilder::new(app, label, url)
        .title(titel)
        .inner_size(860.0, 700.0)
        .min_inner_size(640.0, 480.0)
        .resizable(true)
        .center()
        .build()
    {
        let _ = w.set_focus();
    }
}

/// Menueband in der gewaehlten Sprache bauen: die Flaggen im Web-GUI
/// melden ihre Sprache, und das native Menue folgt derselben Quelle.
fn baue_menue(app: &tauri::AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let sprache = aktuelle_sprache(app);
    let (neu, konfig_titel, hilfe_titel, drucker_t, post_t, db_t, backup_t, mig_t, sich_t, dokus_t) =
        match sprache.as_str() {
            "en" => (
                "🔄 Reload interface",
                "Configuration",
                "Help",
                "Printer/Scanner",
                "Mailboxes",
                "Database",
                "Backup",
                "Migration",
                "Security",
                "Docs",
            ),
            "zh" => (
                "🔄 界面重新加载",
                "配置",
                "帮助",
                "打印机/扫描仪",
                "邮箱",
                "数据库",
                "备份",
                "迁移",
                "安全",
                "文档",
            ),
            "ja" => (
                "🔄 インターフェースを再読み込み",
                "設定",
                "ヘルプ",
                "プリンター/スキャナー",
                "メールボックス",
                "データベース",
                "バックアップ",
                "移行",
                "セキュリティ",
                "ドキュメント",
            ),
            _ => (
                "🔄 Oberfläche neu laden",
                "Konfiguration",
                "Hilfe",
                "Drucker/Scanner",
                "Postfächer",
                "Datenbank",
                "Backup",
                "Migration",
                "Sicherheit",
                "Dokus",
            ),
        };
    let reload = MenuItem::with_id(app, "neu-laden", neu, true, None::<&str>)?;
    let drucker = MenuItem::with_id(app, "cfg-drucker", drucker_t, true, None::<&str>)?;
    let postfaecher = MenuItem::with_id(app, "cfg-mail", post_t, true, None::<&str>)?;
    let datenbank = MenuItem::with_id(app, "cfg-pfade", db_t, true, None::<&str>)?;
    let backup = MenuItem::with_id(app, "cfg-backup", backup_t, true, None::<&str>)?;
    let migration = MenuItem::with_id(app, "cfg-migration", mig_t, true, None::<&str>)?;
    let sicherheit = MenuItem::with_id(app, "cfg-sicherheit", sich_t, true, None::<&str>)?;
    let dokus = MenuItem::with_id(app, "hilfe-dokus", dokus_t, true, None::<&str>)?;
    let hilfe = Submenu::with_items(app, hilfe_titel, true, &[&dokus])?;
    // E-Mails konfiguriert man zentral (Postfächer); ein eigener
    // G-Mail-Punkt wäre eine Dopplung und fehlt daher bewusst.
    let konfig = Submenu::with_items(
        app,
        konfig_titel,
        true,
        &[&drucker, &postfaecher, &datenbank, &backup, &migration, &sicherheit],
    )?;
    Menu::with_items(app, &[&reload, &konfig, &hilfe])
}

/// Sprachmeldung aus der Shell (Flaggen im Web-GUI): Zustand setzen und
/// Menueband in derselben Sprache neu bauen.
#[tauri::command]
fn sprache_melden(app: tauri::AppHandle, lang: String) -> Result<(), String> {
    let laenge = lang.to_lowercase();
    if !["de", "en", "zh", "ja"].contains(&laenge.as_str()) {
        return Err("Unbekannte Sprache".to_string());
    }
    if let Ok(mut zustand) = app.state::<std::sync::Mutex<String>>().lock() {
        *zustand = laenge.clone();
    }
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.set_menu(baue_menue(&app).map_err(|e| e.to_string())?);
    }
    Ok(())
}

/// Custom-Protocol-Proxy (dauerhafte Loesung fuer das App-iframe-Problem):
/// Die App laedt die UI unter athenaeum-app:// und hier injiziert die Rust-
/// Seite das Token in JEDEN Request - kein iframe, keine Cookies, kein
/// Third-Party-Storage, keine Chromium-Richtlinien mehr (Review 21.12.).
fn proxy_anfrage(request: http::Request<Vec<u8>>) -> http::Response<Vec<u8>> {
    let uri = request.uri();
    let mut ziel = server_url();
    ziel.push_str(uri.path());
    if let Some(q) = uri.query() {
        ziel.push('?');
        ziel.push_str(q);
    }
    let methode = match request.method().as_str() {
        "POST" => reqwest::Method::POST,
        "PUT" => reqwest::Method::PUT,
        "DELETE" => reqwest::Method::DELETE,
        "PATCH" => reqwest::Method::PATCH,
        _ => reqwest::Method::GET,
    };
    let mut builder = reqwest::blocking::Client::new()
        .request(methode, &ziel)
        .header("x-athenaeum-token", app_token());
    if !request.body().is_empty() {
        if let Some(v) = request.headers().get("content-type") {
            builder = builder.header("content-type", v.clone());
        }
        builder = builder.body(request.body().to_vec());
    }
    match builder.send() {
        Ok(antwort) => {
            let mut res = http::Response::builder().status(antwort.status().as_u16());
            if let Some(v) = antwort.headers().get("content-type") {
                res = res.header("content-type", v.clone());
            }
            if let Some(v) = antwort.headers().get("content-security-policy") {
                res = res.header("content-security-policy", v.clone());
            }
            static PROXY_GESTARTET: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
            if !PROXY_GESTARTET.swap(true, std::sync::atomic::Ordering::SeqCst) {
                logzeile(&format!("proxy live: {} -> {}", ziel, antwort.status().as_u16()));
            }
            match antwort.bytes() {
                Ok(b) => res.body(b.to_vec()).unwrap_or_else(|_| http::Response::new(Vec::new())),
                Err(_) => http::Response::new(Vec::new()),
            }
        }
        Err(e) => {
            logzeile(&format!("proxy-anfrage fehlgeschlagen: {e}"));
            http::Response::builder()
                .status(502)
                .body(format!("proxy: {e}").into_bytes())
                .unwrap()
        }
    }
}
fn main() {
    let url = server_url();

    tauri::Builder::default()
        .register_uri_scheme_protocol("athenaeum-app", |_ctx, request: http::Request<Vec<u8>>| proxy_anfrage(request))
        .plugin(tauri_plugin_dialog::init())
        .manage(std::sync::Mutex::new(Fortschritt::default()))
        .manage(std::sync::Mutex::new(String::from("de")))
        .invoke_handler(tauri::generate_handler![
            api_anfrage,
            pc_ordner_lesen,
            backups_listen,
            sync_jetzt,
            wiederherstellen,
            migration_export,
            migration_import,
            fortschritt_holen,
            dienst_umschalten,
            master_hinterlegen,
            server_url_holen,
            oeffne_url,
            sprache_melden
        ])
        .setup(move |app| {
            // Menueband oben (natives Menue auf Windows): Oberflaeche,
            // Konfiguration, Hilfe – in der Sprache der Flaggen.
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.set_menu(baue_menue(app.handle())?);
            }

            // Oberflaeche: die Shell-Seite (dist/index.html) bettet die
            // Server-UI per iframe ein – der iframe laeuft in der Server-
            // Origin, damit alle API-Aufrufe derselben Herkunft bleiben.
            // Ein leichter Thread setzt die URL aus der Config, sobald die
            // Shell-Seite existiert (idempotent, also gefahrlos erneut).
            {
                let app2 = app.handle().clone();
                // Die Portable-Sprachwahl reist als Parameter mit: die
                // Server-UI uebernimmt ihn einmalig als Cookie.
                let u = url_mit_token(&match portable_sprache() {
                    Some(s) => format!("{}?lang={}", url, s),
                    None => url.clone(),
                });
                std::thread::spawn(move || {
                    let js = format!(
                        "var r=document.getElementById('ramme');if(r&&r.src.indexOf('{}')!==0)r.src='{}';",
                        u.replace('\\', "\\\\").replace('\'', "\\'"),
                        u.replace('\\', "\\\\").replace('\'', "\\'")
                    );
                    for _ in 0..60 {
                        if let Some(w) = app2.get_webview_window("main") {
                            if w.eval(js.clone()).is_ok() {
                                // eval läuft auch ohne Element; der Retry-
                                // Loop laeuft kurze Zeit weiter und ist
                                // dann fertig, sobald die URL sitzt.
                                std::thread::sleep(std::time::Duration::from_millis(500));
                                if let Some(w) = app2.get_webview_window("main") {
                                    let _ = w.eval(js.clone());
                                    break;
                                }
                            }
                        }
                        std::thread::sleep(std::time::Duration::from_millis(500));
                    }
                });
            }

            // Runner im Prozess: eigener Thread mit eigener Runtime; nicht
            // erreichbare Server werden in 30-s-Takten erneut versucht.
            let u = url.clone();
            std::thread::spawn(move || {
                let rt = match tokio::runtime::Builder::new_multi_thread()
                    .enable_all()
                    .build()
                {
                    Ok(rt) => rt,
                    Err(e) => {
                        logzeile(&format!("Runner-Runtime fehlgeschlagen: {e}"));
                        return;
                    }
                };
                loop {
                    match rt.block_on(athenaeum_runner::helper_loop(&u, false, 0)) {
                        Ok(()) => break,
                        Err(e) => {
                            logzeile(&format!("Runner-Abbruch ({e}) – neuer Versuch in 30 s"));
                            std::thread::sleep(std::time::Duration::from_secs(30));
                        }
                    }
                }
            });
            Ok(())
        })
        .on_menu_event(|app, event| match event.id().as_ref() {
            "neu-laden" => {
                if let Some(w) = app.get_webview_window("main") {
                    // Auch per Menue tokenisiert navigieren (Feedback-Paket 1):
                    // sonst laeuft die Ramme nach dem Neuladen ohne Token.
                    // Cache-Buster: dieselbe src zuzuweisen ist bei iframe-
                    // n oft ein No-op - ein echtes Neuladen will eine andere
                    // URL, daher ein _r-Zeitstempel dahinter.
                    let stempel = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_millis())
                        .unwrap_or(0);
                    let basis = url_mit_token(&server_url());
                    let trenner = if basis.contains('?') { '&' } else { '?' };
                    let js = format!(
                        "var r=document.getElementById('ramme');if(r)r.src='{}';",
                        format!("{}{} _r={}", basis, trenner, stempel).replace(' ', "")
                            .replace('\\', "\\\\")
                            .replace('\'', "\\'")
                    );
                    let _ = w.eval(js);
                }
            }
            "cfg-drucker" => seite_server(app, "cfg-drucker", "printer"),
            "cfg-mail" => seite_server(app, "cfg-mail", "mail"),
            "cfg-pfade" => seite_server(app, "cfg-pfade", "pfade"),
            // Backup-Maske liegt lokal in der App: sie waehlt die Ordner
            // dieses Rechners und startet die Jobs hier.
            "cfg-backup" => oeffne_app_seite(app, "cfg-backup", "backup.html"),
            "cfg-migration" => oeffne_app_seite(app, "cfg-migration", "migration.html"),
            // Sicherheits-Maske liegt lokal: Master-Passwort setzen und auf
            // diesem Rechner hinterlegen (DPAPI-Anmeldespeicher).
            "cfg-sicherheit" => oeffne_app_seite(app, "cfg-sicherheit", "sicherheit.html"),
            "hilfe-dokus" => {
                // Die Sprache wandert explizit mit in die URL: Cookies teilt
                // der WebView2-Zustand ueber Fenster hinweg nicht immer
                // verlaesslich, der Zustand hier kennt sie dagegen sicher.
                let sprache = aktuelle_sprache(app);
                fenster_bei_sprachwechsel_schliessen(app, "hilfe", &sprache);
                seite_oeffnen(
                    app,
                    "hilfe",
                    WebviewUrl::App(format!("help.html?lang={}", sprache).into()),
                    &titel_fuer(app, "hilfe"),
                );
            }
            _ => {}
        })
        .run(tauri::generate_context!())
        .expect("Athenaeum-App konnte nicht starten");
}