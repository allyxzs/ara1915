# ARA 1915 — Sauce Emulsion Lab

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Bata, fio a fio, segure — sua emulsão sobrevive ao prato?**

Um laboratório para vinagretes, molhos cremosos, maioneses e molhos de frigideira: dados óleo, ácido, emulsificante, tempo de bater e temperatura, estima a razão óleo:ácido, a estabilidade da emulsão, o tamanho das gotículas, o máximo de óleo que a base segura e um ritmo seguro de fio, com passos de resgate se talhar.

Local e privado: roda só em `127.0.0.1:19150`, com zero dependências
(só biblioteca padrão), sem nuvem, sem telemetria.
A interface web é trilíngue (inglês padrão, português, espanhol) com
seletor visível e preferência salva.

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

## Como rodar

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

## Testes

```sh
make check   # testes (incl. paridade EN/PT/ES) + diff do gráfico + demo + exemplo
```

## Privacidade

Tudo fica na sua máquina. Sem chamadas de rede, sem contas, sem rastreio.

## Limites honestos

Limites honestos: heurística de cozinha, não ciência de alimentos. Gema crua tem risco de salmonela — use gema pasteurizada, mantenha emulsões refrigeradas e consuma em poucos dias. Na dúvida, descarte.

## Licença

MIT © 2026 allyxzs
