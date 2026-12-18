<p align="center"><img src="assets/demo.gif" alt="ARA 1883 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1883 logo" width="120"></p>

# ARA 1883 — Event Transport Planner

**¿Qué tan rápido puede salir realmente la multitud? Caudal de puertas, despeje y carriles extra.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1883/actions/workflows/ci.yml/badge.svg)

## Qué hace

Planifica el pico de transporte de estadio/festival desde las puertas que listas (personas por minuto, público esperado, ventana de apertura, modo): tiempo de despeje por puerta, uso de la ventana, puerta cuello de botella y carriles extra de 60 personas/min necesarios si el público llega en un pico de 30 minutos.

- Dark premium interface: crowd-flow turnstile gates row (accent `#e879f9`)
- Trilingual interface EN (default) / PT / ES with saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself
- Rust, standard library only, zero dependencies

## Interfaz

![ARA 1883](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar.

```bash
./bin/ara1883 demo
./bin/ara1883 surge exemplo/gates.json
./bin/ara1883 grafico assets/grafico.svg
./bin/ara1883 serve   # http://127.0.0.1:18830
make check
```

## Demostración determinista

```text
ARA 1883 — Event Transport Planner (demo, 2026-12-18)
- North Gate       43 min  good  18000 people via metro at 420/min, clears in 43 min, 47.6% of the 90 min window, 3 extra lanes for a 30 min peak
- South Gate       42 min  good  12600 people via bus at 300/min, clears in 42 min, 46.7% of the 90 min window, 2 extra lanes for a 30 min peak
- East Gate        40 min  warn  7200 people via walk at 180/min, clears in 40 min, 66.7% of the 60 min window, 1 extra lanes for a 30 min peak
- West Gate        35 min  good  8400 people via tram at 240/min, clears in 35 min, 46.7% of the 75 min window, 1 extra lanes for a 30 min peak
- VIP Gate         30 min  warn  2700 people via taxi at 90/min, clears in 30 min, 66.7% of the 45 min window, 0 extra lanes for a 30 min peak
5 gates · 48900 people · combined 1230/min · bottleneck North Gate (43 min) · 7 extra lanes for a 30 min peak
```

## Entrada de ejemplo

See [`exemplo/`](exemplo/) — Datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

## API local

| Method | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1883","porta":18830}` |
| GET | `/api/demo` | resumen determinista de la demostración |
| POST | `/api/surge` | analiza el JSON mostrado en el ejemplo |

## Pruebas

```bash
make test
make check   # tests + chart byte-for-byte diff + demo + example
```

## Privacidad

Funciona solo en `127.0.0.1`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN por defecto, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Los caudales son los que tú suministras y el modelo supone flujo constante; no es una certificación de seguridad de multitudes. Los eventos reales requieren gestión profesional de público, aprobación del recinto y permisos oficiales.

## Licencia

MIT © 2026 allyxzs. Ver [LICENSE](LICENSE).
