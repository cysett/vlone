# Baseline — VODKA v0.5.4 vs VLONE

Upstream baseline: VODKA v0.5.4

## Máquina de Referência

- **CPU:** Intel Core i5-14400F (6 P-cores / 12T + 4 E-cores / 4T)
- **GPU:** NVIDIA GeForce RTX 5060 (8 GB)
- **RAM:** 16 GB
- **SO:** Windows 11 x64

> **Nota histórica:** A medição anterior de `~20 FPS` foi feita na `v0.5.2` (referência histórica) com **Frame Generation 2x ativo** (`gameFG=1` no log) e **não** serve como baseline da `v0.5.4`.

## Tabela Comparativa (FG DESLIGADO para FPS nativo)

| Métrica | A: VODKA v0.5.4 (Original) | A + `teste-001` (env) | B: VLONE-001 |
| --- | --- | --- | --- |
| FPS médio (nativo) | **15–20 FPS** (áudio OK) | *Dispensado* | **15–20 FPS** (áudio OK) |
| 1% low | **5 FPS** | *Dispensado* | **5 FPS** |
| 0,1% low | *Não medido* | *Pendente* | *Pendente* |
| Frame time (ms) | *Não medido* | *Pendente* | *Pendente* |
| RAM (uso / pico) | *Não medido* | *Pendente* | *Pendente* |
| VRAM (uso / pico) | *Não medido* | *Pendente* | *Pendente* |
| CPU (%) | *Não medido* | *Pendente* | *Pendente* |
| GPU (%) | *Não medido* | *Pendente* | *Pendente* |
| Tempo de compilação | *Não medido* | *Pendente* | *Pendente* |
| Tempo de carregamento | *Não medido* | *Pendente* | *Pendente* |
| Estabilidade após 15 min | **13m 20s** (sem crash) | *Pendente* | *Pendente* |
