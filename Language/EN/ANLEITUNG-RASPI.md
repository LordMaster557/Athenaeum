# Guide: Installation on the Raspberry Pi

As of 20 December 2026. This is how our own RasPi (Pi 5, „Raspi-Guard")
stands; every Ubuntu-/Debian-based machine works analogously.

## Prerequisites

- Raspberry Pi OS 64 Bit (Bookworm or newer), Python not needed.
- Tools: `sudo apt-get install -y poppler-utils tesseract-ocr
  tesseract-ocr-deu sane-airscan qpdf` (preview, OCR, scanner, PDF
  tools) – `libreoffice` only for Office previews.
- Rust: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`.

## Data and config

1. Create the data folder: `sudo mkdir -p /srv/athenaeum/daten` and let the
   service user own it.
2. Place `athenaeum.toml` in the data folder (base config); machine
   deviations are written by the app/server into `athenaeum-lokal.toml`
   (same folder), which wins over the base config.
3. Mail storage outside the data folder? Then set `mail_pfad`; the backup
   stream pulls the storage along anyway.

## Build and service

```bash
cd Athenaeum
cargo build --release
```

 systemd unit `athenaeum` (extract):

```ini
[Service]
WorkingDirectory=/srv/athenaeum
ExecStart=/srv/athenaeum/target/release/athenaeum-server
Restart=on-failure
User=<service-user>

[Install]
WantedBy=multi-user.target
```

Then `sudo systemctl daemon-reload`, `sudo systemctl enable --now
athenaeum`. Reachable on port 8420 (`http://<pi>:8420`).

## Firewall and network

Open port 8420 in the home network (`sudo ufw allow 8420/tcp`), do not
forward it outside: the server trusts the network, but no public gateway is
needed. Printer in the same network for the driverless scan way
(`ANLEITUNG-SCANNER.md`).

## Pi as AI fallback

Ollama runs on the Pi only as a slower fallback; the main source is the PC
(see `ANLEITUNG-KI.md`). Config: set `[ki] basis_url` to the PC URL, keep
the fallback URL here.

## Apply an update

Update the repo, `cargo build --release`, `sudo systemctl restart
athenaeum`. Data folder and config stay untouched – that is the whole
trick: update and data are separate worlds.