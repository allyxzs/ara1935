# ARA 1935 — Planificador de Comidas del Congelador

[English](README.md) · [Português](README.pt-BR.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1935 logo">

**Cajones del congelador que te dicen qué descongelar primero.**

![print](assets/print.png)

## Qué hace

Planificador local de comidas congeladas: inventaría tus paquetes, cuenta los días que le quedan a cada uno, arma la fila de uso prioritario, sugiere tiempos de descongelación en la nevera y genera el texto de la etiqueta de cada paquete.

- Fila de uso prioritario ordenada por días restantes, con estado ok / usar pronto / vencido.
- Estimación de descongelación en la nevera por paquete según las porciones, con etiqueta lista para copiar.
- Totales de porciones y urgencias de un vistazo, en un panel de cajones helados.

## Demo (sin conexión, determinista)

```console
$ ./bin/ara1935 demo
ARA 1935 — Freezer Meal Planner (demo, 2026-12-18)
- Berry smoothie packs      -10d left  expired   smoothie · 8 portions · -10d left · thaw ~28h in fridge
- Rice bowls                  5d left  use_soon  bowl · 5 portions · 5d left · thaw ~22h in fridge
- Beef stew                   9d left  use_soon  stew · 6 portions · 9d left · thaw ~24h in fridge
- Veggie curry               50d left  ok_status curry · 4 portions · 50d left · thaw ~20h in fridge
- Chicken soup               70d left  ok_status soup · 4 portions · 70d left · thaw ~20h in fridge
- Herb pesto                105d left  ok_status sauce · 3 portions · 105d left · thaw ~18h in fridge
6 packs · 30 portions · 3 to use first
Note: shelf days are planning estimates; when in doubt, throw it out.
```

## Entrada de ejemplo

`exemplo/inventory.json`:

```json
{
  "items": [
    {
      "name": "Tomato sauce",
      "category": "sauce",
      "portions": 4,
      "frozen_days_ago": 30,
      "shelf_days": 120
    },
    {
      "name": "Chicken portions",
      "category": "protein",
      "portions": 6,
      "frozen_days_ago": 80,
      "shelf_days": 90
    },
    {
      "name": "Frozen peas",
      "category": "vegetable",
      "portions": 8,
      "frozen_days_ago": 20,
      "shelf_days": 180
    }
  ]
}
```

## Gráfico generado por el propio código

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```sh
./bin/ara1935 demo
./bin/ara1935 plan exemplo/inventory.json
./bin/ara1935 grafico assets/grafico.svg
./bin/ara1935 serve   # http://127.0.0.1:19350
make check
```

## API local

| Ruta | Descripción |
|---|---|
| `GET /` | Interfaz web trilingüe (EN/PT/ES) |
| `GET /api/health` | JSON de estado |
| `GET /api/demo` | JSON de la demo determinista |
| `POST /api/plan` | Ejecuta el planificador con tu JSON |

## Pruebas

La suite de pruebas cubre el núcleo, la interfaz trilingüe (diccionarios EN/PT/ES con las mismas claves, selector de idioma guardado en `localStorage`, inglés por defecto) y los tres README enlazados entre sí.

## Privacidad

Todo se ejecuta localmente, solo en `127.0.0.1`. Sin cuentas, sin telemetría, sin red externa, sin dependencias más allá de la biblioteca estándar. Tus datos nunca salen de tu máquina.

## Límites honestos

Nota de seguridad alimentaria: los plazos son estimaciones de planificación que aportas, no una garantía de seguridad. Ante la duda, deséchalo: tira cualquier alimento con olor raro, textura viscosa o quemadura de congelador que no puedas recortar, y sigue las indicaciones oficiales de seguridad alimentaria para descongelar y recalentar. Esta herramienta no sustituye el consejo profesional u oficial.

## Licencia

MIT © 2026 allyxzs. Consulta [LICENSE](LICENSE).
