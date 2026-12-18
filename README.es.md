# ARA 1915 — Sauce Emulsion Lab

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Bate, hilo a hilo, aguanta — ¿sobrevivirá tu emulsión al plato?**

Un laboratorio para vinagretas, aderezos cremosos, mayonesas y salsas de sartén: dados aceite, ácido, emulsionante, tiempo de batido y temperatura, estima la razón aceite:ácido, la estabilidad de la emulsión, el tamaño de gota, el máximo de aceite que aguanta la base y un ritmo seguro de hilo, con pasos de rescate si se corta.

Local y privado: corre solo en `127.0.0.1:19150`, con cero dependencias
(solo biblioteca estándar), sin nube, sin telemetría.
La interfaz web es trilingüe (inglés por defecto, portugués, español) con
selector visible y preferencia guardada.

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

![gráfico](assets/grafico.svg)

## Cómo ejecutar

```sh
make demo        # deterministic offline demo
./bin/ara1915 emulsion exemplo/emulsao.json
./bin/ara1915 grafico assets/grafico.svg
./bin/ara1915 serve   # http://127.0.0.1:19150
./bin/ara1915 --version
```

Campos de entrada: `oil_ml, acid_ml, emulsifier (none|mustard|yolk|lecithin), whisk_min, temp_c` (exemplo/emulsao.json).

## API

- `GET /api/health` → `{"ok":true,"agente":"ara1915","porta":19150}`
- `GET /api/demo` → demo result as JSON
- `POST /api/emulsion` with the example JSON → result as JSON

## Pruebas

```sh
make check   # pruebas (incl. paridad EN/PT/ES) + diff del gráfico + demo + ejemplo
```

## Privacidad

Todo queda en tu máquina. Sin llamadas de red, sin cuentas, sin rastreo.

## Límites honestos

Límites honestos: heurística de cocina, no ciencia de alimentos. La yema cruda conlleva riesgo de salmonela: usa yema pasteurizada, refrigera las emulsiones y consúmelas en pocos días. Ante la duda, deséchala.

## Licencia

MIT © 2026 allyxzs
