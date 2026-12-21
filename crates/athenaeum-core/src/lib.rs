//! Athenaeum-Kern: Konfiguration und gemeinsame Typen.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Gesamte Konfiguration aus `athenaeum.toml`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Auf welchem Port der Server lauscht.
    pub port: u16,
    /// Nur auf diesem Interface lauschen (Standard: nur lokale Netzwerk-Schnittstelle).
    pub bind: String,
    /// API-Token: wenn gesetzt, verlangt der Server fuer alle /api-Endpunkte
    /// den Header `X-Athenaeum-Token` (oder `?token=`); Feedback-Paket 1.
    /// Leer = Auth aus (nur Entwicklung; im LAN stets setzen).
    #[serde(default)]
    pub api_token: String,
    /// Datenordner (DB, Archiv-Store, Konfig).
    pub data_dir: PathBuf,
    /// Hauptort der Dokument-Ordnerstruktur (`Bereich/Typ/…`).
    /// None = `data_dir/bibliothek`. Wechselt der Pfad, zieht der Dienst
    /// beim Start alle Dokumente um (Migration).
    #[serde(default)]
    pub bibliothek_pfad: Option<PathBuf>,
    /// Wurzel der Mail-Ablage: Mails liegen unter
    /// `<mail_pfad>/<Adresse oder Konto>/<Ordner>/…`. None = `data_dir/Mails`.
    /// Wie bei `bibliothek_pfad`: Wechselt der Pfad, zieht der Dienst beim
    /// Start alle Mails um (Migration).
    #[serde(default)]
    pub mail_pfad: Option<PathBuf>,
    /// Watch-Ordner, deren neue Dateien automatisch ingestet werden.
    pub watch_dirs: Vec<PathBuf>,
    /// OCR-Einstellungen.
    pub ocr: OcrConfig,
    /// Optionale lokale KI (Ollama).
    pub ai: AiConfig,
    /// Mail-Import (IMAP) – Phase 3.
    pub mail: MailConfig,
    /// Externe IMAP-Postfaecher aus der Maschinen-Datei (App-Konfiguration):
    /// jeder Eintrag bekommt einen eigenen Hintergrund-Abruf.
    #[serde(default)]
    pub imap_konten: Vec<ImapKontoConfig>,
    /// Auto-Regeln aus der Config (Toml-Schlüssel `[[regeln]]`);
    /// leer = eingebaute Standard-Regeln. Sobald ein Eintrag steht,
    /// ersetzt die Liste die Standards komplett.
    #[serde(default)]
    pub regeln: Vec<RegelConfig>,
    /// Scanner-Anbindung (Pull per sane-airscan/eSCL).
    #[serde(default)]
    pub scan: ScanConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            port: 8420,
            // Sichere Vorgabe: nur localhost. Fuer LAN-Betrieb (z. B. Pi)
            // bind bewusst in der Config setzen - und erst dann mit
            // Token-Absicherung betreiben (Feedback-Review 21.12.).
            bind: "127.0.0.1".into(),
            data_dir: PathBuf::from("daten"),
            api_token: String::new(),
            bibliothek_pfad: None,
            mail_pfad: None,
            watch_dirs: vec![PathBuf::from("eingang")],
            ocr: OcrConfig::default(),
            ai: AiConfig::default(),
            mail: MailConfig::default(),
            imap_konten: Vec::new(),
            regeln: Vec::new(),
            scan: ScanConfig::default(),
        }
    }
}

/// Scanner-Anbindung: der Pi holt sich den Scan vom Drucker (Pull),
/// legt ihn in den Watch-Ordner und die ingest-Pipeline nimmt ihn auf.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ScanConfig {
    /// Scanner-Integration aktivieren (/api/scan + UI-Knopf).
    pub aktiv: bool,
    /// Geräte-URI, z. B. escl:http://192.0.2.30:8080 (siehe scanimage -L).
    pub gerät: String,
    /// Scan-Quelle, z. B. ADF oder Flatbed.
    pub quelle: String,
    /// Ausgabeformat: "pdf" (empfohlen, durchsuchbare Archiv-Datei) oder "png".
    #[serde(default = "default_format")]
    pub format: String,
    /// Auflösung in dpi.
    pub auflösung: u32,
}

fn default_format() -> String {
    "pdf".into()
}

impl Default for ScanConfig {
    fn default() -> Self {
        Self {
            aktiv: false,
            gerät: String::new(),
            quelle: "ADF".into(),
            format: default_format(),
            auflösung: 300,
        }
    }
}

/// Eine Auto-Regel in `athenaeum.toml`, z. B.:
/// [[regeln]]
/// schluesselwoerter = ["nebenkosten", "betriebskosten"]
/// bereiche = ["Wohnung"]
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RegelConfig {
    /// Trefferwörter (werden gegen kleingeschriebenen Text geprüft,wortanfangs-bewusst).
    pub schluesselwoerter: Vec<String>,
    /// Dokumenttyp, der vorgeschlagen werden soll (optional).
    pub typ: Option<String>,
    /// Bereichs-Namen, die vorgeschlagen werden (exakt oder Präfix-Treffer).
    pub bereiche: Vec<String>,
}

impl Default for RegelConfig {
    fn default() -> Self {
        Self {
            schluesselwoerter: Vec::new(),
            typ: None,
            bereiche: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct OcrConfig {
    /// Pfad zum tesseract-Binary (Standard: im PATH).
    pub tesseract: String,
    /// Spracherkennung, z. B. "deu+eng".
    pub sprachen: String,
}

impl Default for OcrConfig {
    fn default() -> Self {
        Self {
            tesseract: "tesseract".into(),
            sprachen: "deu+eng".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AiConfig {
    /// Auto-Tags/Zusammenfassung nur mit lokalem Ollama.
    pub aktiv: bool,
    /// Basis-URL des lokalen Ollama (Hauptinstanz).
    pub basis_url: String,
    /// Zweite Adresse, falls die erste nicht antwortet (z. B. Ollama auf dem Pi).
    #[serde(default)]
    pub basis_url_fallback: String,
    /// Zu nutzendes Modell (Hauptinstanz).
    pub modell: String,
    /// Modell auf der Fallback-Adresse; leer = wie `modell`.
    #[serde(default)]
    pub modell_fallback: String,
    /// Wie viel Dokumenttext an das Modell geht (Zeichen).
    #[serde(default)]
    pub kontext_zeichen: usize,
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            aktiv: false,
            basis_url: "http://127.0.0.1:11434".into(),
            basis_url_fallback: String::new(),
            modell: "llama3.2".into(),
            modell_fallback: String::new(),
            kontext_zeichen: 1500,
        }
    }
}

/// Mail-Import (IMAP): bewusst OHNE Geheimnisse in der Datei – Passwort kommt
/// aus der Umgebung (`ATHENAEUM_MAIL_PASS`) oder aus dem In-Memory-Prompt der
/// UI und verlässt nie den RAM. Hier stehen nur unkritische Fahrplandaten.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MailConfig {
    /// Import aktivieren (Knopf + Hintergrund-Poll).
    pub aktiv: bool,
    /// IMAP-Server, z. B. imap.gmail.com oder imap.eigene-domain.de.
    pub imap_server: String,
    /// Port, Standard 993 (TLS).
    pub port: u16,
    /// "tls" (implizit, Port 993) oder "starttls" (Port 143).
    pub sicher: String,
    /// Postfach/Ordner, z. B. INBOX.
    pub ordner: String,
    /// Kontobuchstabe für IMAP-Login.
    pub benutzer: String,
    /// Abstand der Hintergrund-Polls in Sekunden.
    pub abstand_sekunden: u64,
}

/// Ein externes IMAP-Postfach aus der Maschinen-Datei (`athenaeum-lokal.toml`):
/// der Server ruft es im Hintergrund ab, ohne dass ein Runner nötig ist.
/// Das Passwort liegt bewusst in dieser (heimnetz-internen) Datei, damit der
/// Abruf unbeaufsichtigt laeuft.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ImapKontoConfig {
    /// Anzeigename des Kontos (für die Maske und die Leiste).
    pub name: String,
    /// IMAP-Server, z. B. imap.gmail.com.
    pub server: String,
    /// Port, Standard 993 (TLS).
    pub port: u16,
    /// "tls" oder "starttls".
    pub sicher: String,
    /// Postfach/Ordner, z. B. INBOX.
    pub ordner: String,
    /// Kontobuchstabe für IMAP-Login.
    pub benutzer: String,
    /// Passwort (Heimnetz-Datei; leer = Konto bleibt ungefragt aus).
    pub passwort: Option<String>,
    /// Abruf aktiv?
    pub aktiv: bool,
}

impl Default for ImapKontoConfig {
    fn default() -> Self {
        Self {
            name: String::new(),
            server: String::new(),
            port: 993,
            sicher: "tls".into(),
            ordner: "INBOX".into(),
            benutzer: String::new(),
            passwort: None,
            aktiv: true,
        }
    }
}

impl Default for MailConfig {
    fn default() -> Self {
        Self {
            aktiv: false,
            imap_server: String::new(),
            port: 993,
            sicher: "tls".into(),
            ordner: "INBOX".into(),
            benutzer: String::new(),
            abstand_sekunden: 900,
        }
    }
}

impl Config {
    /// Konfiguration laden; fehlt die Datei, gilt alles Default.
    /// Daneben liegt eine maschinen-geschriebene Ueberschreibungs-Datei
    /// (`athenaeum-lokal.toml`, z. B. aus der App-Config); ihre Werte
    /// gewinnen, die Kommentar-Datei bleibt unangetastet.
    pub fn laden(pfad: &Path) -> anyhow::Result<Self> {
        let mut wert: toml::Value = if pfad.exists() {
            toml::from_str(&std::fs::read_to_string(pfad)?)?
        } else {
            toml::Value::Table(Default::default())
        };
        let lokal = pfad.with_file_name("athenaeum-lokal.toml");
        if lokal.exists() {
            let ueber: toml::Value = toml::from_str(&std::fs::read_to_string(&lokal)?)?;
            zusammenfuehren(&mut wert, ueber);
        }
        Ok(wert.try_into()?)
    }

    /// Pfad zur Konfigurationsdatei im Datenordner.
    pub fn konfig_pfad(data_dir: &Path) -> PathBuf {
        data_dir.join("athenaeum.toml")
    }

    /// Pfad zur maschinen-geschriebenen Ueberschreibungs-Datei im Datenordner.
    pub fn lokal_pfad(data_dir: &Path) -> PathBuf {
        data_dir.join("athenaeum-lokal.toml")
    }
}

/// Tiefes Zusammenfuehren von TOML-Werten: Tabellen verschmelzen, Einzel-
/// werte ueberschreiben (die Ueberschreibung gewinnt).
fn zusammenfuehren(ziel: &mut toml::Value, ueber: toml::Value) {
    let beide_tabellen =
        matches!(ueber, toml::Value::Table(_)) && matches!(ziel, toml::Value::Table(_));
    if beide_tabellen {
        if let (toml::Value::Table(z), toml::Value::Table(u)) = (ziel, ueber) {
            for (schluessel, wert) in u {
                match z.get_mut(&schluessel) {
                    Some(ziel_wert) => zusammenfuehren(ziel_wert, wert),
                    None => {
                        z.insert(schluessel, wert);
                    }
                }
            }
        }
        return;
    }
    *ziel = ueber;
}

impl Config {
    /// Hauptort der Dokument-Ordnerstruktur; Standard: `<daten>/bibliothek`.
    pub fn bibliothek_root(&self) -> PathBuf {
        self.bibliothek_pfad
            .clone()
            .unwrap_or_else(|| self.data_dir.join("bibliothek"))
    }
}