# VLONE

Upstream baseline: VODKA v0.5.4

Fork independente em PT-BR do **[VODKA v0.5.4](https://github.com/skuza-oss/vodka/releases/tag/v0.5.4)** (commit `901ec6c`), uma camada de compatibilidade standalone para Windows x64 baseada em Direct3D 12, derivada do `larp`.

> **Licença:** GPL-3.0-or-later (herdada do VODKA / `larp`).  
> **Aviso:** Este repositório não contém arquivos proprietários do jogo, assets originais, saves privados ou SDKs proprietários.

## Meta Principal

- **30 FPS nativos, estáveis e sustentados** (sem Frame Generation), eliminando picotes de áudio e stuttering em PCs modestos.
- **Máquina de referência:** Intel Core i5-14400F · NVIDIA GeForce RTX 5060 (8 GB) · 16 GB RAM · Windows 11 x64.
- **Preservação de cache:** Caches de shaders e pipelines da `v0.5.3`/`v0.5.4` são preservados.

## Documentação e Testes (PT-BR)

- [docs/AUDITORIA_INICIAL.md](docs/AUDITORIA_INICIAL.md) — Origem (`v0.5.4`), auditoria das melhorias `v0.5.3`/`v0.5.4` e política de cache.
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — Arquitetura do projeto.
- [docs/PERFORMANCE.md](docs/PERFORMANCE.md) — Diagnóstico de áudio/stuttering, metodologia de medição e auditoria de memória (16 GB).
- [docs/OPTIMIZATIONS.md](docs/OPTIMIZATIONS.md) — Registro de alterações (`VLONE-001` e propostas).
- [docs/ROADMAP.md](docs/ROADMAP.md) — Fases do projeto.
- [docs/PROJECT_STATUS.md](docs/PROJECT_STATUS.md) — Estado atual.
- [benchmarks/baseline-vodka.md](benchmarks/baseline-vodka.md) — Tabela comparativa A/B (`v0.5.4` vs VLONE).
- [testes/teste-001-perfil-12t.ps1](testes/teste-001-perfil-12t.ps1) — Script de teste A/B sem recompilar.

## Requisitos Oficiais (herdados da v0.5.4)

- Windows 10 ou 11 x64 e CPU x86-64-v3 com AVX2.
- **GPU NVIDIA GeForce RTX** (AMD e Intel não são suportadas).
- Direct3D 12 com Shader Model 6.6, Resource Binding Tier 3 e suporte a waves de 32 lanes (DXR para Ray Tracing).

## Como Compilar

```powershell
cargo build --release
```
