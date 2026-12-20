// Athenaeum-App (Tauri, Stand 20.12.2026):
// Fenster in derselben Designsprache; der Thunderbird-Runner (Crate
// athenaeum-runner) lebt im Prozess und traegt den Ein-Knopf-Vertrag:
// Aufträge aus der Server-Queue werden hier abgearbeitet, der
// Konsolen-Helfer ist nur noch die Bruecke bis hierher.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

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

fn main() {
    let url = server_url();
    tauri::Builder::default()
        .setup(move |_app| {
            // Runner im Prozess: ein eigener Thread mit eigener Runtime,
            // damit Fenster und Queue einander nie in die Quere kommen.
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
                if let Err(e) = rt.block_on(athenaeum_runner::helper_loop(&u, false, 0)) {
                    eprintln!("Runner beendet: {e}");
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Athenaeum-App konnte nicht starten");
}