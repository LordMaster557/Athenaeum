# Anleitung: Installation auf dem Raspberry Pi

Stand 20.12.2026. So steht unser eigener RasPi (Pi 5, „Raspi-Guard") auf
Beinen; jede Ubuntu-/Debian-basierte Maschine funktioniert analog.

## Voraussetzungen

- Raspberry Pi OS 64 Bit (Bookworm oder neuer), Python nicht nötig.
- Werkzeuge: `sudo apt-get install -y poppler-utils tesseract-ocr
  tesseract-ocr-deu sane-airscan qpdf` (Vorschau, OCR, Scanner, PDF-
  Werkzeuge) – `libreoffice` nur für Office-Vorschauen.
- Rust: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`.

## Daten und Config

1. Daten-Ordner anlegen: `sudo mkdir -p /srv/athenaeum/daten` und dem
   Dienst-Benutzer gehören lassen.
2. `athenaeum.toml` in den Daten-Ordner legen (Basis-Config); maschinelle
   Abweichungen schreibt die App/der Server in `athenaeum-lokal.toml`
   (gleicher Ordner), die vor der Basis-Config gewinnt.
3. Mail-Ablage außerhalb des Daten-Ordners? Dann `mail_pfad` setzen; der
   Sicherungs-Stream zieht die Ablage ohnehin mit.

## Bauen und Dienst

```bash
cd Athenaeum
cargo build --release
```

 systemd-Unit `athenaeum` (Auszug):

```ini
[Service]
WorkingDirectory=/srv/athenaeum
ExecStart=/srv/athenaeum/target/release/athenaeum-server
Restart=on-failure
User=<dienst-benutzer>

[Install]
WantedBy=multi-user.target
```

Danach `sudo systemctl daemon-reload`, `sudo systemctl enable --now
athenaeum`. Erreichbar unter Port 8420 (`http://<pi>:8420`).

## Firewall und Netz

Port 8420 im Heimnetz öffnen (`sudo ufw allow 8420/tcp`), nicht nach außen
durchreichen: der Server vertraut dem Netz, aber kein öffentliches Gateway
braucht. Drucker im gleichen Netz für den treiberlosen Scan-Weg
(`ANLEITUNG-SCANNER.md`).

## Pi als KI-Fallback

Ollama läuft auf dem Pi nur als langsamer Fallback; die Hauptquelle ist der
PC (siehe `ANLEITUNG-KI.md`). Config: `[ki] basis_url` auf die PC-URL
setzen, Fallback-URL hier halten.

## Update einspielen

Repo aktualisieren, `cargo build --release`, `sudo systemctl restart
athenaeum`. Daten-Ordner und Config bleiben unberührt – das ist der ganze
Trick: Update und Daten sind getrennte Welten.