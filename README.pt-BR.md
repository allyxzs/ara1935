# ARA 1935 — Planejador de Refeições do Freezer

[English](README.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1935 logo">

**Gavetas do freezer que dizem o que descongelar primeiro.**

![print](assets/print.png)

## O que faz

Planejador local de refeições congeladas: inventaria seus pacotes, conta os dias restantes de cada um, monta a fila de uso prioritário, sugere tempos de descongelamento na geladeira e gera o texto da etiqueta de cada pacote.

- Fila de uso prioritário ordenada pelos dias restantes, com status ok / usar logo / vencido.
- Estimativa de descongelamento na geladeira por pacote conforme as porções, com etiqueta pronta para copiar.
- Totais de porções e urgências de relance, num painel de gavetas geladas.

## Demo (offline, determinística)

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

## Entrada de exemplo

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

## Gráfico gerado pelo próprio código

![grafico](assets/grafico.svg)

## Como rodar

```sh
./bin/ara1935 demo
./bin/ara1935 plan exemplo/inventory.json
./bin/ara1935 grafico assets/grafico.svg
./bin/ara1935 serve   # http://127.0.0.1:19350
make check
```

## API local

| Rota | Descrição |
|---|---|
| `GET /` | Interface web trilíngue (EN/PT/ES) |
| `GET /api/health` | JSON de saúde |
| `GET /api/demo` | JSON da demo determinística |
| `POST /api/plan` | Roda o planejador no seu JSON |

## Testes

A suíte de testes cobre o núcleo, a interface trilíngue (dicionários EN/PT/ES com as mesmas chaves, seletor de idioma salvo em `localStorage`, inglês por padrão) e os três READMEs linkados entre si.

## Privacidade

Tudo roda localmente, só em `127.0.0.1`. Sem contas, sem telemetria, sem rede externa, sem dependências além da biblioteca padrão. Seus dados nunca saem da sua máquina.

## Limites honestos

Nota de segurança alimentar: os prazos são estimativas de planejamento fornecidas por você, não garantia de segurança. Na dúvida, descarte — jogue fora qualquer item com cheiro estranho, textura viscosa ou queimadura de freezer que não dê para aparar, e siga as orientações oficiais de segurança alimentar para descongelar e reaquecer. Esta ferramenta não substitui orientação profissional ou oficial.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
