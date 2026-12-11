# Registro de Otimizações — VLONE

Upstream baseline: VODKA v0.5.4

---

## VLONE-001 — Detecção de P-cores em CPUs híbridas para heurísticas de 6C/12T

*(Portado da branch histórica `vlone/base-v0.5.2` para a base oficial `v0.5.4`.)*

- **Herdado:** Heurísticas de prioridade de threads (`crates/larp-hle/src/modules/placement.rs:614`), boost MMCSS `"Games"` (`crates/larp-gpu/src/host.rs:5880`) e divisão de submits (`crates/larp-gpu/src/host/sendprep.rs:38, 87`) usavam `std::thread::available_parallelism() <= 12`. No `i5-14400F` (16 threads: 6 P-cores/12T + 4 E-cores), o valor `16` desativava essas proteções mesmo com o jogo preso apenas aos P-cores (`LARP_CORES=fast`).
- **Modificado:** Criado `crates/larp-gpu/src/cpuclass.rs` (`fast_class_logical()` e `frame_logical()`) e substituído `available_parallelism()` nos 4 pontos citados.
- **Motivo:** Eliminar picotes no áudio e reduzir stuttering no `i5-14400F` reativando as proteções de `<= 12T`.
- **Resultado esperado:** Fim do picote de áudio e menos stuttering; FPS nativo igual ou maior.
- **Resultado medido:** **15–20 FPS** média, **5 FPS** 1% low, áudio OK — **sem ganho mensurável** em relação ao `v0.5.4` original (`A`). O gargalo real dos 15–20 FPS / 5 FPS 1% low está em outro ponto (provavelmente GPU/VRAM 8 GB, compilação/pipeline ou CPU/present).
- **Possíveis efeitos colaterais:** Menos submits paralelos por frame (`parts = 2`, `min_weight = 512`) em CPUs híbridas com `<= 12` P-threads; em CPUs com `> 12` P-threads nada muda.

---

## VLONE-002 — Limites adaptativos de compilação e memória para 16 GB de RAM *(Proposto)*

- **Status:** Proposto — aguardando baseline da `v0.5.4` original.
- **Objetivo:** Avaliar se os limites de `wait_for_commit_headroom` (2 GiB / 3 GiB) e a seleção de workers de compilação precisam de ajuste fino para PCs com 16 GB de RAM.
