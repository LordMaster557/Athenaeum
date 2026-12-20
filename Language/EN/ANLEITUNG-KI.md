# Guide: AI – Ollama and the recommended models

As of 20 December 2026. The ground rule stays: everything local, no cloud,
no telemetry – therefore the model runs on your own machine, never as a
service of foreign hands.

## Where Ollama comes from

- Download from `ollama.com` (Windows, macOS, Linux) or on the Pi via
  `curl -fsSL https://ollama.com/install.sh | sh`.
- Then `ollama serve` (resp. the service) and pull a model, e.g.
  `ollama pull qwen2.5:7b-instruct-q4_K_M`.

## Recommended models (Qwen family)

- **`qwen2.5:7b-instruct-q4_K_M`** – the quiet compromise: it understands
  amounts, deadlines and file references well and runs smoothly on a PC
  with 16 GB RAM.
- **`qwen2.5:3b-instruct-q4_K_M`** – for weaker hardware and the Pi as
  fallback: faster, slightly less fine, but reliable in sum.
- Try larger only when the hardware carries it and the suggestion queue
  really has work to do.

## Why the models are not shipped along

The weights are gigabyte-heavy and thus neither placeable in the binary
nor in the repo – and shipping them along would unite every network block
and every licence question in itself. Therefore: one-command installation
(`ollama pull …`) plus the recommendation here, so that the way from zero
to a recognisable suggestion stands in two lines. The app itself ships no
models, it only speaks to the URL.

## Connection to Athenaeum

Config in the data folder (`athenaeum.toml`), section `[ki]`:

```toml
[ki]
aktiv = true
basis_url = "http://127.0.0.1:11434"   # main source: this PC
fallback_url = "http://192.0.2.10:11434"  # Pi as slower fallback
modell = "qwen2.5:7b-instruct-q4_K_M"
```

- **Trust level:** AI effects land as suggestions in the confirmation
  queue; an auto mode stays out deliberately (user decision).
- **Rules first:** deterministic keyword rules run immediately and for
  free; the model takes over the grey zones and the naming work.
- **Switchable at any time:** `basis_url`/`fallback_url` and `modell` are
  config, not build – the change PC ↔ Pi is one entry, no rebuild.