<p align="center"><img src="assets/demo.gif" alt="Demo do ARA 1135" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="Logo do ARA 1135" width="120"></p>

# ARA 1135 — Companheiro de Visão

**Seus olhos, acompanhados com calma: pausas 20-20-20, luz do dia, sono e piscadas — só na sua máquina.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1135/actions/workflows/ci.yml/badge.svg)

ARA 1135 · Companheiro de Visão — acompanha rotinas e cuidados de visão (família ARA 11xx).

## O que faz

A partir dos números de um dia — horas de tela, pausas feitas, maior período contínuo, minutos ao ar livre, horas de sono, lembrete de piscar e eventual mudança súbita de visão — ele calcula:

- Pausas 20-20-20 esperadas (uma a cada 20 minutos de tela) e sua aderência %
- Score de rotina 0–100 com quatro componentes: pausas/piscadas (35%), maior período contínuo (30%), tempo ao ar livre contra a meta de 120 minutos (20%), sono 7–9 h (15%)
- Minutos até a próxima pausa e a agenda completa de pausas (deslocamentos em minutos)
- Avisos gentis e traduzíveis — e um aviso **urgente** se você relatar mudança súbita de visão
- Herói com íris ciano/violeta, três números grandes 20 · 20 · 20 e contagem interativa de 20 segundos olhando longe
- Interface trilíngue EN (padrão) / PT / ES com preferência salva, CLI + API JSON local, demo determinística offline, gráfico SVG gerado pelo próprio código

## Interface

![ARA 1135](assets/print.png)

## Gráfico gerado pelo próprio código

![gráfico](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão do Rust, sem crates externas.

```bash
./bin/ara1135 demo
./bin/ara1135 demo --lang pt        # ou --lang es
./bin/ara1135 assess exemplo/rotina.json
./bin/ara1135 grafico assets/grafico.svg
./bin/ara1135 serve   # http://127.0.0.1:11350
make check
```

## Demo determinística

```text
ARA 1135 — Vision Companion (demo, 2026-12-17)
routine score 47.5/100 (attention)
20-20-20 adherence 56.0% · breaks 14/25
components breaks/stretch/outdoor/sleep 47.6 / 31.3 / 37.5 / 92.9
next break in 0 min
warnings: break_due_now, breaks_low, stretch_long, outdoor_low, sleep_low, blink_reminder_off
break schedule (min): 20, 40, 60, 80, 100, 120, 140, 160, 180, 200, 220, 240, 260, 280, 300, 320, 340, 360, 380, 400, 420, 440, 460, 480, 500
```

## Exemplo de entrada

Veja [`exemplo/rotina.json`](exemplo/rotina.json) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline:

```json
{"screen_hours": 8.5, "breaks_taken": 14, "longest_stretch_min": 75, "current_stretch_min": 35, "outdoor_min": 45, "sleep_hours": 6.5, "blink_reminder": false, "sudden_vision_change": false}
```

`current_stretch_min` é opcional; sem ele, a posição no bloco atual de 20 minutos é derivada do tempo de tela.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1135","porta":11350}` |
| GET | `/api/demo` | avaliação da demo determinística |
| POST | `/api/assess` | avalia um objeto JSON de rotina (campos acima) |

## Testes

```bash
make test
make check   # testes + diff byte a byte do gráfico + demo + exemplo
```

## Privacidade

Roda só em `127.0.0.1:11350`, offline, sem telemetria, sem CDN e sem nuvem. Seus dados nunca saem da sua máquina. A interface é trilíngue (EN padrão, PT, ES) com a preferência salva em `localStorage`.

## Limites honestos

É um companheiro local de rotina a partir dos números que você fornece. **Não** diagnostica nada e **não** substitui oftalmologista nem optometrista. A regra 20-20-20, a meta de 120 minutos ao ar livre e a faixa de sono de 7–9 h são guias gerais de rotina, não prescrições médicas. **Perda súbita de visão, flashes de luz, cortina ou sombra sobre a visão, ou dor ocular precisam de atendimento oftalmológico urgente imediatamente** — o agente marca como urgente a mudança súbita de visão relatada, mas não detecta sintomas sozinho. Mantenha exames de vista regulares.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
