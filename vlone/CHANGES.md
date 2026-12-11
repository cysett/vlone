# Registro de Alterações do VLONE (`CHANGES.md`)

Todas as modificações feitas no VLONE em relação ao VODKA `v0.5.2` (`9ce1d887eb00`) são registradas aqui.

---

## VLONE-001 — Detecção de P-cores em CPUs híbridas para heurísticas de 6C/12T

- **Herdado:** Heurísticas de prioridade de threads do jogo (`crates/larp-hle/src/modules/placement.rs:613`), boost MMCSS `"Games"` em `larp-relay`/`larp-land` (`crates/larp-gpu/src/host.rs:5862`) e divisão de submits (`crates/larp-gpu/src/host/sendprep.rs:37, 87`) usavam `std::thread::available_parallelism() <= 12`. Em CPUs híbridas como o `i5-14400F` (16 threads: 6 P-cores/12T + 4 E-cores), o valor `16` desativava essas proteções, mesmo com o jogo preso apenas aos P-cores (`LARP_CORES=fast`).
- **Modificado:**
  - Criado `crates/larp-gpu/src/cpuclass.rs` (`pub mod cpuclass` em `crates/larp-gpu/src/lib.rs`) com `fast_class_logical()` e `frame_logical()` (consulta `GetLogicalProcessorInformationEx(RelationProcessorCore)` e usa os processadores da classe de eficiência mais alta em CPUs híbridas, com override `LARP_FRAME_LOGICAL` e fallback para `available_parallelism`).
  - Substituído `available_parallelism()` por `frame_logical()` nos 4 pontos citados (`host.rs`, `sendprep.rs` x2, `placement.rs`).
- **Motivo:** Eliminar picotes no áudio e reduzir stuttering no `i5-14400F` ao reativar automaticamente as proteções de `<= 12T` quando o trabalho de frame roda apenas nos 12 threads dos P-cores.
- **Resultado esperado:** Fim do picote de áudio e menos stuttering; FPS nativo igual ou maior.
- **Resultado medido:** *Pendente (aguardando medição A/B do usuário com Frame Generation desligado).*
- **Possíveis efeitos colaterais:** Menos submits paralelos por frame (`parts = 2`, `min_weight = 512`) em CPUs híbridas com `<= 12` P-threads; em CPUs com `> 12` P-threads ou `LARP_CORES=free`/`title`, o comportamento não muda.
