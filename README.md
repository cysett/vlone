# VLONE

Fork independente em PT-BR do **[VODKA v0.5.2](https://github.com/skuza-oss/vodka/releases/tag/v0.5.2)** (commit `9ce1d887eb00`), uma camada de compatibilidade standalone para Windows x64 baseada em Direct3D 12, derivada do `larp`.

> **Licença:** GPL-3.0-or-later (herdada do VODKA / `larp`).  
> **Aviso:** Este repositório não contém arquivos proprietários do jogo, assets originais, saves privados ou SDKs proprietários.

## Objetivo do Projeto

- **Meta de desempenho:** **30 FPS nativos e sustentados** (sem Frame Generation) como requisito mínimo, eliminando picotes de áudio e stuttering.
- **Máquina de referência:** Intel Core i5-14400F · NVIDIA GeForce RTX 5060 · 16 GB RAM · Windows 10/11 x64.
- **Preservação de cache:** Manter compatibilidade com caches de shaders do VODKA `v0.5.0`/`v0.5.1`/`v0.5.2` (não invalidar caches por renomeação).

## Estado Atual

- **Investigação 001:** [vlone/INVESTIGACAO-001.md](vlone/INVESTIGACAO-001.md) — diagnóstico do áudio picotando e stuttering em CPUs híbridas (`i5-14400F`).
- **Teste rápido (sem recompilar):** [vlone/testes/teste-001-perfil-12t.ps1](vlone/testes/teste-001-perfil-12t.ps1) — simula o perfil `<= 12T` via variáveis de ambiente.
- **Alteração VLONE-001:** detecção automática dos P-cores em `crates/larp-gpu/src/cpuclass.rs` para reativar as proteções de 6C/12T sem perder compatibilidade.

## Documentação Técnica (`vlone/`)

- [vlone/ORIGIN.md](vlone/ORIGIN.md) — Origem exata (`v0.5.2`, commit `9ce1d887eb00`), licença e remotes.
- [vlone/ARCHITECTURE.md](vlone/ARCHITECTURE.md) — Arquitetura herdada (`apps/larp`, `crates/`, `launcher/`, `scripts/`, `shaders/`).
- [vlone/CACHE-POLICY.md](vlone/CACHE-POLICY.md) — Regras de preservação do cache de shaders e pipelines.
- [vlone/MEMORY-AUDIT.md](vlone/MEMORY-AUDIT.md) — Auditoria de memória, fila de escrita de pipelines e backpressure.
- [vlone/BASELINE.md](vlone/BASELINE.md) — Comparativo técnico entre VODKA v0.5.2 original (A) e VLONE (B).
- [vlone/CHANGES.md](vlone/CHANGES.md) — Histórico detalhado de todas as alterações feitas no VLONE.

## Requisitos Oficiais (herdados da v0.5.2)

- Windows 10 ou 11 x64 e CPU x86-64-v3 com AVX2.
- **GPU NVIDIA GeForce RTX** (AMD e Intel não são suportadas).
- Direct3D 12 com Shader Model 6.6, Resource Binding Tier 3 e suporte a waves de 32 lanes (DXR para Ray Tracing).

## Como Compilar

```powershell
cargo build --release
```
