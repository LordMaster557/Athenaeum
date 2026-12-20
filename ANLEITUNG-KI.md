# Anleitung: KI – Ollama und die empfohlenen Modelle

Stand 20.12.2026. Grundregel bleibt: alles lokal, keine Cloud, keine
Telemetrie – deshalb läuft das Modell auf eigenem Gerät, nie als Dienst
fremder Hände.

## Woher Ollama kommt

- Download von `ollama.com` (Windows, macOS, Linux) oder auf dem Pi per
  `curl -fsSL https://ollama.com/install.sh | sh`.
- Danach `ollama serve` (bzw. Dienst) und ein Modell ziehen, z. B.
  `ollama pull qwen2.5:7b-instruct-q4_K_M`.

## Empfohlene Modelle (Qwen-Familie)

- **`qwen2.5:7b-instruct-q4_K_M`** – der heimliche Kompromiss: gut
  verständliche Auszeichnung von Beträgen, Fristen und Aktenzeichen, läuft
  auf einem PC mit 16 GB RAM flüssig.
- **`qwen2.5:3b-instruct-q4_K_M`** – für schwächere Hardware und den Pi als
  Fallback: schneller, etwas weniger finely, aber zuverlässig in der Summe.
- Grösser erst versuchen, wenn die Hardware trägt und die Vorschlags-Queue
  wirklich Arbeit macht.

## Warum die Modelle nicht mitgeliefert werden

Die Gewichte sind gigabyte­schwer und damit weder im Binary noch im Repo
platzierbar – und eine Mitlieferung würde jede Netz-Sperre und jede
Lizenzfrage in sich vereinigen. Deshalb: Ein-Befehl-Installation
(`ollama pull …`) plus Empfehlung hier, damit der Weg von null bis
erkennendem Vorschlag in zwei Zeilen steht. Die App selbst bringt keine
Modelle mit, sie spricht nur die URL an.

## Anbindung an Athenaeum

Config im Daten-Ordner (`athenaeum.toml`), Sektion `[ki]`:

```toml
[ki]
aktiv = true
basis_url = "http://127.0.0.1:11434"   # Hauptquelle: dieser PC
fallback_url = "http://192.0.2.10:11434"  # Pi als langsamer Fallback
modell = "qwen2.5:7b-instruct-q4_K_M"
```

- **Vertrauens-Stufe:** KI-Wirkungen landen als Vorschläge in der
  Bestätigungs-Queue; ein Auto-Modus bleibt bewusst aus (User-Entscheid).
- **Regeln zuerst:** deterministische Schlüsselwort-Regeln laufen sofort und
  gratis; das Modell übernimmt die Grauzonen und die Namensarbeit.
- **Umschaltbar jederzeit:** `basis_url`/`fallback_url` und `modell` sind
  Config, kein Build – der Wechsel PC ↔ Pi ist ein Eintrag, kein Umbau.