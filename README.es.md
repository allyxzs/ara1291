<p align="center"><img src="assets/demo.gif" alt="Demo de ARA 1291" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo de ARA 1291" width="120"></p>

# ARA 1291 — Consultor de Marketing Local

**Diagnóstico de presencia local para negocios de barrio: lista de canales, un anillo de puntuación honesto y los cuellos de botella ordenados por qué corregir primero — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1291/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1291 diagnostica la presencia de marketing local de un negocio a partir de notas que aportas para diez canales: perfil de Google, reseñas, sitio web, redes sociales, WhatsApp, fotos, horarios, SEO local, ofertas y fachada/letrero. Cada canal tiene nota (0–100), impacto (1–10) y esfuerzo (1–10).

- **Puntuación general** ponderada por el impacto: un perfil débil en Google pesa más que un letrero débil; clasificada **fuerte** (≥75), **aceptable** (≥55), **débil** (≥35) o **crítica** (<35)
- **Cuellos de botella ordenados** por prioridad = brecha × impacto ÷ esfuerzo (brecha = 100 − nota): mayor ganancia de clientes por el menor trabajo primero
- **Victorias rápidas** señaladas donde el esfuerzo ≤ 3
- Una acción recomendada concreta por canal, en el idioma de la interfaz
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada: riel lateral con la lista de canales, un gran anillo de puntuación en conic-gradient y la lista ordenada de cuellos de botella, en un panel oscuro amarillo
- CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

## Interfaz

![ARA 1291](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar de Rust, cero crates.

```bash
./bin/ara1291 demo
./bin/ara1291 demo --lang es
./bin/ara1291 diagnose exemplo/diagnostico.json
./bin/ara1291 grafico assets/grafico.svg
./bin/ara1291 serve   # http://127.0.0.1:12910
make check
```

## Demo determinista

Negocio ficticio, fecha de referencia fija 2026-12-17, totalmente sin conexión. Salida real:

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

La panadería marca **51.77 (débil)**: las fotos (prioridad 252.00) y el perfil de Google (174.00) son los mayores cuellos de botella, y ambos son victorias rápidas.

## Ejemplo de entrada

Mira [`exemplo/diagnostico.json`](exemplo/diagnostico.json):

```json
{"business": "Horizonte Bakery & Cafe", "channels": [{"channel": "google_profile", "score": 42, "impact": 9, "effort": 3}, {"channel": "photos", "score": 28, "impact": 7, "effort": 2}]}
```

Canales conocidos: `google_profile`, `reviews`, `website`, `social`, `whatsapp`, `photos`, `hours`, `local_seo`, `offers`, `signage`. Los canales desconocidos, duplicados y valores fuera de rango se rechazan con error.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1291","porta":12910}` |
| GET | `/api/demo` | diagnóstico de la demo determinista |
| POST | `/api/diagnose` | diagnostica `{"business":"...","channels":[...]}` (score 0–100, impact/effort 1–10) |

## Pruebas

```bash
make test
make check   # pruebas + diff del gráfico byte a byte + demo + diagnóstico del ejemplo
```

Las pruebas cubren la puntuación ponderada, el ranking de prioridades, las victorias rápidas, la validación, el gráfico y la página trilingüe (mismo conjunto de claves i18n en EN/PT/ES) y los READMEs.

## Privacidad

Funciona solo en `127.0.0.1:12910`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Es un organizador local a partir de notas que aportas. **No** lee Google, redes sociales ni sitios de reseñas, no mide el flujo real de clientes y no sustituye a un profesional de marketing que conoce tu calle. El ranking es tan honesto como las notas que introduces.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
