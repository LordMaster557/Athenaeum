# Setting up the scanner – without drivers (HP OfficeJet & Co.)

Athenaeum pulls scans from the scanner over the network (**pull via
network**, eSCL/AirScan, HTTP-based) – **no manufacturer driver** is
installed, neither on the server nor on a client PC. Exactly because of that
the path works 1:1 later in the Windows app: the app calls the same server
button, and the server pulls from the printer.

## How it works

- The server runs `scanimage` (from the package `sane-airscan`) with a
  device URI of the form `escl:http://<scanner-ip>:<port>` – that is
  eSCL/WS-Scan over HTTP, not a driver path.
- The scan lands first in the **staging area** (`daten/scan-zwischenablage`),
  is verified and only then placed atomically into the watch folder
  (`eingang/`); the ingest pipeline pulls it in from there (OCR, FTS,
  suggestions).
- If the machine is overloaded („Device busy", e.g. the ADF still occupied),
  the server waits briefly and tries again; every failure writes a line to
  `daten/scan-fehler.log` – the first address book when puzzling.

## Prerequisites

1. Printer and server in the **same network** (HP OfficeJet Pro 8610 or a
   comparable eSCL-capable device; eSCL/WS-Scan is usually active out of the
   box on HP – if needed check it in the printer's web interface under
   network).
2. On the server: `sudo apt-get install -y sane-airscan` – provides
   `scanimage` together with the eSCL backend. Nothing more.
3. Optional: make the printer's IP known (`escl:http://10.27.10.x:…`).

## Setup (config)

In `athenaeum.toml` (data folder), section at the end of the file:

```toml
[scan]
aktiv = true
gerät = "escl:http://192.0.2.30:80"   # example; determine below
quelle = "ADF"                          # default; selectable per call
format = "pdf"                          # pdf (recommended) or png
auflösung = 300
```

Then: `sudo systemctl restart athenaeum`.

**Determine the device URI:** run `scanimage -L` on the server – the printed
device line (e.g. `device \`escl:http://…' said …`) contains the URI; enter
the part between backticks in `gerät`.

## Operation

- **Web GUI:** the buttons „Vom Einzug holen" (ADF) and „Vom Glas einlesen"
  (flatbed) call `POST /api/scan?quelle=ADF` resp. `?quelle=Flatbed`; the
  source is selectable per call, the config only the default.
- **App:** the same buttons in the menu band / interface – the app itself
  needs no driver and no scanner libraries, it speaks to the server.
- The scanned document appears quite regularly in the list: OCR text,
  suggestions, area/type – the AI sets the scan title automatically.

## Troubleshooting

| Symptom | first place to check |
|---|---|
| „Scanner ist nicht aktiviert" | `[scan] aktiv = true` and service restarted? |
| „Kein Scanner-Gerät konfiguriert" | `gerät` set? URI from `scanimage -L`? |
| „scanimage startet nicht" | package `sane-airscan` installed? |
| „Device busy" | ADF/flatbed occupied or print job active – retry kicks in; log: `daten/scan-fehler.log` |
| Scan stays out | check staging area, then the service's ingest journal |

## Why without drivers?

Drivers are client maintenance: per machine, per OS version, per printer
firmware. eSCL is a network protocol: the server speaks to the printer,
every client speaks to the server. That keeps the project at its core
promise – **everything local, little to maintain, portable for foreign
hands too**.