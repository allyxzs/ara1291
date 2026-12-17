<p align="center"><img src="assets/demo.gif" alt="Demo do ARA 1291" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 1291" width="120"></p>

# ARA 1291 — Consultor de Marketing Local

**Diagnóstico de presença local para negócios de bairro: checklist de canais, um anel de score honesto e os gargalos ranqueados pelo que corrigir primeiro — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1291/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1291 diagnostica a presença de marketing local de um negócio a partir de notas que você fornece para dez canais: perfil no Google, avaliações, site, redes sociais, WhatsApp, fotos, horários, SEO local, ofertas e fachada/letreiro. Cada canal tem nota (0–100), impacto (1–10) e esforço (1–10).

- **Score geral** ponderado pelo impacto: um perfil fraco no Google pesa mais que um letreiro fraco; classificado **forte** (≥75), **razoável** (≥55), **fraco** (≥35) ou **crítico** (<35)
- **Gargalos ranqueados** por prioridade = lacuna × impacto ÷ esforço (lacuna = 100 − nota): maior ganho de clientes pelo menor trabalho primeiro
- **Vitórias rápidas** sinalizadas onde o esforço ≤ 3
- Uma ação recomendada concreta por canal, no idioma da interface
- Interface trilíngue EN (padrão) / PT / ES com preferência salva: trilho lateral com o checklist de canais, um grande anel de score em conic-gradient e a lista de gargalos ranqueados, em dashboard escuro amarelo
- CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## Interface

![ARA 1291](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão do Rust, zero crates.

```bash
./bin/ara1291 demo
./bin/ara1291 demo --lang pt
./bin/ara1291 diagnose exemplo/diagnostico.json
./bin/ara1291 grafico assets/grafico.svg
./bin/ara1291 serve   # http://127.0.0.1:12910
make check
```

## Demo determinística

Negócio fictício, data de referência fixa 2026-12-17, totalmente offline. Saída real:

```text
ARA 1291 — Local Marketing Consultant (demo, 2026-12-17)
Horizonte Bakery & Cafe — overall score 51.77 (weak)
 1. photos          score  28.0 gap  72.0 impact  7.0 effort  2.0 priority  252.00 -> action_photos [quick win]
 2. google_profile  score  42.0 gap  58.0 impact  9.0 effort  3.0 priority  174.00 -> action_google_profile [quick win]
 3. reviews         score  35.0 gap  65.0 impact  8.0 effort  4.0 priority  130.00 -> action_reviews
 4. local_seo       score  31.0 gap  69.0 impact  9.0 effort  5.0 priority  124.20 -> action_local_seo
 5. hours           score  85.0 gap  15.0 impact  6.0 effort  1.0 priority   90.00 -> action_hours [quick win]
10 channels · 6 quick wins: photos, google_profile, hours, offers, whatsapp, social
```

A padaria marca **51.77 (fraco)**: fotos (prioridade 252.00) e o perfil no Google (174.00) são os maiores gargalos — e os dois são vitórias rápidas.

## Exemplo de entrada

Veja [`exemplo/diagnostico.json`](exemplo/diagnostico.json):

```json
{"business": "Horizonte Bakery & Cafe", "channels": [{"channel": "google_profile", "score": 42, "impact": 9, "effort": 3}, {"channel": "photos", "score": 28, "impact": 7, "effort": 2}]}
```

Canais conhecidos: `google_profile`, `reviews`, `website`, `social`, `whatsapp`, `photos`, `hours`, `local_seo`, `offers`, `signage`. Canais desconhecidos, duplicados e valores fora da faixa são rejeitados com erro.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1291","porta":12910}` |
| GET | `/api/demo` | diagnóstico da demo determinística |
| POST | `/api/diagnose` | diagnostica `{"business":"...","channels":[...]}` (score 0–100, impact/effort 1–10) |

## Testes

```bash
make test
make check   # testes + diff do gráfico byte a byte + demo + diagnóstico do exemplo
```

Os testes cobrem o score ponderado, o ranking de prioridades, as vitórias rápidas, a validação, o gráfico e a página trilíngue (mesmo conjunto de chaves i18n em EN/PT/ES) e os READMEs.

## Privacidade

Roda só em `127.0.0.1:12910`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

É um organizador local a partir de notas que você fornece. Ele **não** lê o Google, redes sociais nem sites de avaliação, não mede fluxo real de clientes e não substitui um profissional de marketing que conhece a sua rua. O ranking é tão honesto quanto as notas que você alimenta.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
