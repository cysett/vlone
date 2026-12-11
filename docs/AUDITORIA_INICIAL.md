# Auditoria Inicial — VLONE

Upstream baseline: VODKA v0.5.4

- **Repositório Upstream:** https://github.com/skuza-oss/vodka
- **Release Base:** https://github.com/skuza-oss/vodka/releases/tag/v0.5.4
- **Tag Base:** `v0.5.4`
- **Commit Base:** `901ec6ca149c3440dbd732abfc98f64d00438ffe` (`901ec6c`)
- **Data de Migração:** 10 de dezembro de 2026
- **Branch Local:** `vlone/base-v0.5.4`
- **Licença:** GPL-3.0-or-later (herdada do VODKA / `larp`)
- **Remotes Git:**
  - `origin`: `https://github.com/cysett/vlone.git` (repositório independente VLONE)
  - `upstream`: `https://github.com/skuza-oss/vodka.git` (push `DISABLED`)

## 1. Melhorias da v0.5.3 e v0.5.4 a Preservar

1. **DLSS Frame Generation em GPUs de 8 GB:** `crates/larp-gpu/src/streamline.rs:63-67, ~1075` — aceita `sl::Result::eWarnOutOfVRAM` (`39`) em `slDLSSGGetState` e `slDLSSGSetOptions`, evitando que o watchdog desligue o DLSS-G quando a VRAM passa de ~7 GB.
2. **Monitoramento de RAM física + virtual e limite de 8 workers:** `crates/larp-gpu/src/pipeline/make.rs:~1515` (`wait_for_commit_headroom`) e `crates/larp-gpu/src/copystat.rs:478` — monitora `ullAvailPhys` e `ullAvailPageFile` (reduz abaixo de 2 GiB, retoma acima de 3 GiB; limita a 8 workers em PCs de 32 GB).
3. **Detecção correta do disco do pagefile:** `launcher/src-tauri/src/pcsetup.rs:262-309` — lê `PagingFiles` e `ExistingPageFiles` em vez de presumir `C:`.
4. **Estabilidade, mouse, câmera, motion vectors, device-removed, Async Compute, filas gráficas, pipelines, VRAM e prioridade de recursos:** herdados integralmente da sequência `v0.5.2 -> v0.5.3 -> v0.5.4` sem regressões.

## 2. Política de Preservação de Caches

- A atualização `v0.5.3 -> v0.5.4` preserva todos os caches de shaders e pipelines.
- Caminho padrão: `%LOCALAPPDATA%\larp\cache` (`LARP_CACHE_DIR`).
- `crates/larp-gpu/src/shader_cache.rs:174` calcula o hash usando `larp_shader::sources()` + `include_str!("shader_cache.rs")`.
- **Regra:** Nunca alterar `shader_cache.rs`, `crates/larp-shader/` ou identificadores `"larp"`/`"vodka"` usados em caminhos/chaves de cache por motivos cosméticos.

## 3. Histórico: Base Anterior (Referência Histórica)

- O trabalho inicial do projeto foi feito sobre a `v0.5.2` (commit `9ce1d887eb00`) e permanece preservado na branch histórica `vlone/base-v0.5.2` apenas como referência histórica.
