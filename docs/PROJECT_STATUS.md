# Estado do Projeto — VLONE

Upstream baseline: VODKA v0.5.4

- **Base atual:** VODKA `v0.5.4` (tag `v0.5.4`, commit `901ec6ca149c3440dbd732abfc98f64d00438ffe`), branch `vlone/base-v0.5.4`.
- **Histórico:** Branch `vlone/base-v0.5.2` preservada no repositório apenas como referência histórica.
- **Otimizações aplicadas:** `VLONE-001` portado para `v0.5.4` (`crates/larp-gpu/src/cpuclass.rs` + 4 call sites).
- **Cache de shaders:** Preservado (nenhuma alteração em `crates/larp-shader/` ou `crates/larp-gpu/src/shader_cache.rs`).
- **Próximo passo:** Usuário atualizar a instalação local para VODKA `v0.5.4` oficial, medir a baseline A com Frame Generation desligado e comparar com `testes/teste-001-perfil-12t.ps1` e o binário `B` (`vlone-build\v0.5.4\vodka.exe`).
