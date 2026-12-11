# Estado do Projeto — VLONE

Upstream baseline: VODKA v0.5.4

- **Base atual:** VODKA `v0.5.4` (tag `v0.5.4`, commit `901ec6ca149c3440dbd732abfc98f64d00438ffe`), branch `vlone/base-v0.5.4` e `main`.
- **Histórico:** Branch `vlone/base-v0.5.2` preservada no repositório apenas como referência histórica.
- **Ambiente de teste A/B preparado:**
  - **Pasta A (VODKA v0.5.4 original):** `C:\Users\Administrador\Downloads\vodka-win64` (SHA-256 do `vodka-win64.zip`: `390db9da2c6b7a8dfd61b92788b3648462d8c8716c157499d5423fb32dea4381`).
  - **Pasta B (VLONE-001):** `C:\Users\Administrador\Downloads\vodka-win64-vlone` (com `vlone-build\v0.5.4\vodka.exe`).
  - **Frame Generation:** desligado (`off`) em `settings.ini` e `launcher-config.json` (com backups `.bak`) para medição de FPS nativo.
- **Otimizações aplicadas:** `VLONE-001` portado para `v0.5.4` (`crates/larp-gpu/src/cpuclass.rs` + 4 call sites).
- **Cache de shaders:** Preservado (nenhuma alteração em `crates/larp-shader/` ou `crates/larp-gpu/src/shader_cache.rs`).
- **Próximo passo:** Usuário medir a baseline A com Frame Generation desligado e comparar com `testes/teste-001-perfil-12t.ps1` e a pasta B (`vodka-win64-vlone`).
