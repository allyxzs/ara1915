# ARA 1915 — Sauce Emulsion Lab

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Whisk, drizzle, hold — will your emulsion survive the plate?**

A laboratory for vinaigrettes, creamy dressings, mayonnaise-style sauces and pan sauces: given oil, acid, emulsifier, whisking time and temperature it estimates the oil:acid ratio, emulsion stability, droplet size, the maximum oil the base can hold and a safe drizzle rate, with rescue steps if it breaks.

Local-first and private: it runs only on `127.0.0.1:19150`, with zero
dependencies (standard library only), no cloud, no telemetry.
The web interface is trilingual (English by default, Português, Español)
with a visible selector and a saved preference.

## Demo

```
ARA 1915 — Sauce Emulsion Lab (demo, 2026-12-18)
creamy dressing — stable emulsion (oil:acid 3.0:1, mustard)
1 · Bloom the base       mustard + acid, whisk 20 s   Disperse the emulsifier in the acid before any oil arrives.
2 · Drizzle the oil      max 44 ml/min                180 ml of oil in a thin thread, whisking constantly.
3 · Whisk to droplets    16 µm droplets               Smaller droplets = thicker, glossier, longer-lived emulsion.
4 · Capacity check       oil 75% of 75% cap           This base holds up to 180 ml of oil for 60 ml of acid.
5 · If it splits         rescue bowl                  Whisk a spoon of warm water (or fresh yolk) in a clean bowl and drizzle the broken sauce into it.
6 · Store                fridge, few days             Raw yolk carries salmonella risk: pasteurised yolk, refrigerate, eat soon.
stability 100% · ratio 3.0:1 · droplets 16 µm · max oil 180 ml
```

![print](assets/print.png)

![chart](assets/grafico.svg)

## Run

```sh
make demo        # deterministic offline demo
./bin/ara1915 emulsion exemplo/emulsao.json
./bin/ara1915 grafico assets/grafico.svg
./bin/ara1915 serve   # http://127.0.0.1:19150
./bin/ara1915 --version
```

Input fields: `oil_ml, acid_ml, emulsifier (none|mustard|yolk|lecithin), whisk_min, temp_c` (exemplo/emulsao.json).

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1915","porta":19150}`
- `GET /api/demo` → demo result as JSON
- `POST /api/emulsion` with the example JSON → result as JSON

## Tests

```sh
make check   # tests (incl. EN/PT/ES parity) + chart byte-diff + demo + example
```

## Privacy

Everything stays on your machine. No network calls, no accounts, no tracking.

## Honest limits

Honest limits: a kitchen heuristic, not food science. Raw egg yolk carries salmonella risk — use pasteurised yolk, keep emulsions refrigerated and eat within a few days. When in doubt, throw it out.

## License

MIT © 2026 allyxzs
