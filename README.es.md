<p align="center"><img src="assets/demo.gif" alt="Demo de ARA 1135" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo de ARA 1135" width="120"></p>

# ARA 1135 — Compañero de Visión

**Tus ojos, acompañados con calma: pausas 20-20-20, luz del día, sueño y parpadeos — solo en tu máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1135/actions/workflows/ci.yml/badge.svg)

ARA 1135 · Companheiro de Visão — acompaña rutinas y cuidados de la visión (familia ARA 11xx).

## Qué hace

A partir de los números de un día — horas de pantalla, pausas hechas, período continuo más largo, minutos al aire libre, horas de sueño, recordatorio de parpadear y un eventual cambio súbito de visión — calcula:

- Pausas 20-20-20 esperadas (una cada 20 minutos de pantalla) y tu adherencia %
- Puntuación de rutina 0–100 con cuatro componentes: pausas/parpadeos (35%), período continuo más largo (30%), tiempo al aire libre contra la meta de 120 minutos (20%), sueño 7–9 h (15%)
- Minutos hasta la próxima pausa y la agenda completa de pausas (desplazamientos en minutos)
- Avisos amables y traducibles — y un aviso **urgente** si reportas un cambio súbito de visión
- Héroe con iris cian/violeta, tres números grandes 20 · 20 · 20 y cuenta interactiva de 20 segundos mirando lejos
- Interfaz trilingüe EN (predeterminado) / PT / ES con preferencia guardada, CLI + API JSON local, demo determinista sin conexión, gráfico SVG generado por el propio código

## Interfaz

![ARA 1135](assets/print.png)

## Gráfico generado por el propio código

![gráfico](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar de Rust, sin crates externos.

```bash
./bin/ara1135 demo
./bin/ara1135 demo --lang es        # o --lang pt
./bin/ara1135 assess exemplo/rotina.json
./bin/ara1135 grafico assets/grafico.svg
./bin/ara1135 serve   # http://127.0.0.1:11350
make check
```

## Demo determinista

```text
ARA 1135 — Vision Companion (demo, 2026-12-17)
routine score 47.5/100 (attention)
20-20-20 adherence 56.0% · breaks 14/25
components breaks/stretch/outdoor/sleep 47.6 / 31.3 / 37.5 / 92.9
next break in 0 min
warnings: break_due_now, breaks_low, stretch_long, outdoor_low, sleep_low, blink_reminder_off
break schedule (min): 20, 40, 60, 80, 100, 120, 140, 160, 180, 200, 220, 240, 260, 280, 300, 320, 340, 360, 380, 400, 420, 440, 460, 480, 500
```

## Ejemplo de entrada

Mira [`exemplo/rotina.json`](exemplo/rotina.json) — datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión:

```json
{"screen_hours": 8.5, "breaks_taken": 14, "longest_stretch_min": 75, "current_stretch_min": 35, "outdoor_min": 45, "sleep_hours": 6.5, "blink_reminder": false, "sudden_vision_change": false}
```

`current_stretch_min` es opcional; sin él, la posición en el bloque actual de 20 minutos se deriva del tiempo de pantalla.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1135","porta":11350}` |
| GET | `/api/demo` | evaluación de la demo determinista |
| POST | `/api/assess` | evalúa un objeto JSON de rutina (campos de arriba) |

## Pruebas

```bash
make test
make check   # pruebas + diff byte a byte del gráfico + demo + ejemplo
```

## Privacidad

Corre solo en `127.0.0.1:11350`, sin conexión, sin telemetría, sin CDN y sin nube. Tus datos nunca salen de tu máquina. La interfaz es trilingüe (EN predeterminado, PT, ES) con la preferencia guardada en `localStorage`.

## Límites honestos

Es un compañero local de rutina a partir de los números que aportas. **No** diagnostica nada y **no** sustituye a un oftalmólogo ni a un optometrista. La regla 20-20-20, la meta de 120 minutos al aire libre y la franja de sueño de 7–9 h son guías generales de rutina, no prescripciones médicas. **La pérdida súbita de visión, destellos de luz, una cortina o sombra sobre la visión, o dolor ocular necesitan atención oftalmológica urgente de inmediato** — el agente marca como urgente el cambio súbito de visión reportado, pero no detecta síntomas por sí solo. Mantén exámenes de la vista regulares.

## Licencia

MIT © 2026 allyxzs. Mira [LICENSE](LICENSE).
