// Athenaeum-App (Tauri, Stand 20.12.2026):
// - Fenster in derselben Designsprache; die Oberflaeche laeuft als WebView
//   gegen den Server (dieselbe index.html, UI-Vertrag §6).
// - Menueband oben: Oberflaeche neu laden, Konfiguration (Drucker/Scanner,
//   Postfaecher, G-Mail) und Hilfe inkl. Dokus.
// - Der Thunderbird-Runner (Crate athenaeum-runner) lebt im Prozess und
//   traegt den Ein-Knopf-Vertrag; nicht erreichbare Server werden alle
//   30 s erneut versucht.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::menu::{Menu, MenuItem, Submenu};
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

/// Ein Konfigurations-/Hilfe-Fenster holen oder erzeugen (doppelte Fenster
/// werden nur nach vorn geholt).
fn seite_oeffnen(app: &AppHandle, label: &str, seite: &str, titel: &str) {
    if let Some(w) = app.get_webview_window(label) {
        let _ = w.set_focus();
        return;
    }
    if let Ok(w) = WebviewWindowBuilder::new(app, label, WebviewUrl::App(seite.into()))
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
            let reload = MenuItem::with_id(app, "neu-laden", "Oberflaeche neu laden", true, None::<&str>)?;
            let drucker = MenuItem::with_id(app, "cfg-drucker", "Drucker/Scanner…", true, None::<&str>)?;
            let postfaecher = MenuItem::with_id(app, "cfg-mail", "Postfächer…", true, None::<&str>)?;
            let gmail = MenuItem::with_id(app, "cfg-gmail", "G-Mail…", true, None::<&str>)?;
            let hilfe = MenuItem::with_id(app, "hilfe", "Hilfe & Dokus…", true, None::<&str>)?;
            let konfig = Submenu::with_items(
                app,
                "Konfiguration",
                true,
                &[&drucker, &postfaecher, &gmail],
            )?;
            let menue = Menu::with_items(app, &[&reload, &konfig, &hilfe])?;
            app.set_menu(menue)?;

            // Oberflaeche als WebView gegen den Server laden; faellt der
            // Server aus, bleibt die Platzhalter-Seite mit Hinweis stehen.
            if let Some(w) = app.get_webview_window("main") {
                match url.parse::<tauri::Url>() {
                    Ok(z) => {
                        if let Err(e) = w.navigate(z) {
                            eprintln!("Server-UI nicht erreichbar ({e}) – Platzhalter bleibt sichtbar");
                        }
                    }
                    Err(e) => eprintln!("Server-URL unbrauchbar ({e}) – Platzhalter bleibt sichtbar"),
                }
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
                        eprintln!("Runner-Runtime fehlgeschlagen: {e}");
                        return;
                    }
                };
                loop {
                    match rt.block_on(athenaeum_runner::helper_loop(&u, false, 0)) {
                        Ok(()) => break,
                        Err(e) => {
                            eprintln!("Runner-Abbruch ({e}) – neuer Versuch in 30 s");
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
                    if let Ok(z) = server_url().parse::<tauri::Url>() {
                        let _ = w.navigate(z);
                    }
                }
            }
            "cfg-drucker" => seite_oeffnen(
                app,
                "cfg-drucker",
                "settings-printer.html",
                "Konfiguration · Drucker/Scanner",
            ),
            "cfg-mail" => seite_oeffnen(
                app,
                "cfg-mail",
                "settings-mail.html",
                "Konfiguration · Postfächer",
            ),
            "cfg-gmail" => seite_oeffnen(
                app,
                "cfg-gmail",
                "settings-gmail.html",
                "Konfiguration · G-Mail",
            ),
            "hilfe" => seite_oeffnen(app, "hilfe", "help.html", "Hilfe & Dokus"),
            _ => {}
        })
        .run(tauri::generate_context!())
        .expect("Athenaeum-App konnte nicht starten");
}