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
fn seite_server(app: &AppHandle, label: &str, seite: &str, titel: &str) {
    let url = format!("{}/config/{seite}.html", server_url());
    match url.parse::<tauri::Url>() {
        Ok(z) => seite_oeffnen(app, label, tauri::WebviewUrl::External(z), titel),
        Err(_) => logzeile(&format!("Konfigurations-URL unbrauchbar: {url}")),
    }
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
                z.strip_prefix("server_url")
                    .and_then(|r| r.split('=').nth(1))
                    .map(|v| v.trim().trim_matches('"').to_string())
            })
        })
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "http://192.0.2.10:8420".to_string())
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

fn main() {
    let url = server_url();

    tauri::Builder::default()
        .setup(move |app| {
            // Menueband oben (natives Menue auf Windows): Oberflaeche,
            // Konfiguration, Hilfe.
            let reload = MenuItem::with_id(app, "neu-laden", "Oberfläche neu laden", true, None::<&str>)?;
            let drucker = MenuItem::with_id(app, "cfg-drucker", "Drucker/Scanner", true, None::<&str>)?;
            let postfaecher = MenuItem::with_id(app, "cfg-mail", "Postfächer", true, None::<&str>)?;
            let datenbank = MenuItem::with_id(app, "cfg-pfade", "Datenbank", true, None::<&str>)?;
            let backup = MenuItem::with_id(app, "cfg-backup", "Backup", true, None::<&str>)?;
            let dokus = MenuItem::with_id(app, "hilfe-dokus", "Dokus", true, None::<&str>)?;
            let hilfe = Submenu::with_items(app, "Hilfe", true, &[&dokus])?;
            // E-Mails konfiguriert man zentral (Postfächer); ein eigener
            // G-Mail-Punkt wäre eine Dopplung und fehlt daher bewusst.
            let konfig = Submenu::with_items(
                app,
                "Konfiguration",
                true,
                &[&drucker, &postfaecher, &datenbank, &backup],
            )?;
            let menue = Menu::with_items(app, &[&reload, &konfig, &hilfe])?;
            // Das Menueband gehoert nur dem Hauptfenster; Hilfs- und
            // Konfigurationsfenster bleiben ohne doppelte Leiste.
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.set_menu(menue);
            }

            // Oberflaeche: die Shell-Seite (dist/index.html) bettet die
            // Server-UI per iframe ein – der iframe laeuft in der Server-
            // Origin, damit alle API-Aufrufe derselben Herkunft bleiben.
            // Ein leichter Thread setzt die URL aus der Config, sobald die
            // Shell-Seite existiert (idempotent, also gefahrlos erneut).
            {
                let app2 = app.handle().clone();
                let u = url.clone();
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
                    let js = format!(
                        "var r=document.getElementById('ramme');if(r)r.src='{}';",
                        server_url().replace('\\', "\\\\").replace('\'', "\\'")
                    );
                    let _ = w.eval(js);
                }
            }
            "cfg-drucker" => seite_server(
                app,
                "cfg-drucker",
                "printer",
                "Konfiguration · Drucker/Scanner",
            ),
            "cfg-mail" => seite_server(app, "cfg-mail", "mail", "Konfiguration · Postfächer"),
            "cfg-pfade" => seite_server(app, "cfg-pfade", "pfade", "Konfiguration · Datenbank"),
            "cfg-backup" => seite_server(app, "cfg-backup", "backup", "Konfiguration · Backup & Wiederherstellung"),
            "hilfe-dokus" => seite_oeffnen(
                app,
                "hilfe",
                WebviewUrl::App("help.html".into()),
                "Hilfe & Dokus",
            ),
            _ => {}
        })
        .run(tauri::generate_context!())
        .expect("Athenaeum-App konnte nicht starten");
}