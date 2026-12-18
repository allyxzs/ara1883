<p align="center"><img src="assets/demo.gif" alt="ARA 1883 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1883 logo" width="120"></p>

# ARA 1883 — Event Transport Planner

**Quão rápido a multidão consegue sair de verdade? Vazão dos portões, escoamento e faixas extras.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1883/actions/workflows/ci.yml/badge.svg)

## O que faz

Planeja o pico de transporte de estádio/festival a partir dos portões que você lista (pessoas por minuto, público esperado, janela de abertura, modal): tempo de escoamento por portão, uso da janela, portão gargalo e faixas extras de 60 pessoas/min necessárias se o público chegar num pico de 30 minutos.

- Dark premium interface: crowd-flow turnstile gates row (accent `#e879f9`)
- Trilingual interface EN (default) / PT / ES with saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself
- Rust, standard library only, zero dependencies

## Interface

![ARA 1883](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão.

```bash
./bin/ara1883 demo
./bin/ara1883 surge exemplo/gates.json
./bin/ara1883 grafico assets/grafico.svg
./bin/ara1883 serve   # http://127.0.0.1:18830
make check
```

## Demonstração determinística

```text
ARA 1883 — Event Transport Planner (demo, 2026-12-18)
- North Gate       43 min  good  18000 people via metro at 420/min, clears in 43 min, 47.6% of the 90 min window, 3 extra lanes for a 30 min peak
- South Gate       42 min  good  12600 people via bus at 300/min, clears in 42 min, 46.7% of the 90 min window, 2 extra lanes for a 30 min peak
- East Gate        40 min  warn  7200 people via walk at 180/min, clears in 40 min, 66.7% of the 60 min window, 1 extra lanes for a 30 min peak
- West Gate        35 min  good  8400 people via tram at 240/min, clears in 35 min, 46.7% of the 75 min window, 1 extra lanes for a 30 min peak
- VIP Gate         30 min  warn  2700 people via taxi at 90/min, clears in 30 min, 66.7% of the 45 min window, 0 extra lanes for a 30 min peak
5 gates · 48900 people · combined 1230/min · bottleneck North Gate (43 min) · 7 extra lanes for a 30 min peak
```

## Entrada de exemplo

See [`exemplo/`](exemplo/) — Dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Method | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1883","porta":18830}` |
| GET | `/api/demo` | resumo determinístico da demonstração |
| POST | `/api/surge` | analisa o JSON mostrado no exemplo |

## Testes

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidade

Roda só em `127.0.0.1`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

As vazões são as que você fornece e o modelo supõe fluxo constante; não é uma certificação de segurança de multidões. Eventos reais exigem gestão profissional de público, aprovação do local e alvarás oficiais.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
