# Auditoria de Memória do VLONE (Base v0.5.2)

Este documento registra os mecanismos de gerenciamento de memória existentes na `v0.5.2` antes de qualquer otimização de memória no VLONE.

## 1. Fila Limitada de Escrita de Pipelines e Backpressure por Condvar

- **Local:** `crates/larp-gpu/src/pipeline/blobs.rs:804-895`
- **Mecanismo:**
  - `queue_cap(headroom)` (`blobs.rs:807-809`) calcula `(h / 8).clamp(QUEUE_FLOOR, QUEUE_CAP)` a partir de `crate::host::available_commit_headroom()` (`crates/larp-gpu/src/host.rs:610`), limitado a `QUEUE_CAP` (256 MiB conforme changelog da v0.5.2).
  - `queue()` (`blobs.rs:877-895`) reserva `len` bytes de `QUEUED_BYTES` com `room_patience()`.
  - Threads worker (`waits_for_room()`, `blobs.rs:795-797`) aguardam em `Condvar` até `ROOM_PATIENCE`; threads do título usam `Duration::ZERO` e descartam o blob se a fila estiver cheia (incrementando `COUNTS.no_room`).
  - Quantidade de writers (`writer_count(logical)`, `blobs.rs:841-843`) é limitada a `(logical / 4).clamp(2, 4)`.

## 2. Throttling de Compilação por Commit Headroom

- **Local:** `crates/larp-gpu/src/pipeline/make.rs:1482-1493, 1821` e `crates/larp-gpu/src/pipeline.rs:1083`
- **Mecanismo:**
  - `effective_compile_slots(max_threads, commit_headroom)` reduz os workers de compilação quando `available_commit_headroom()` cai abaixo de `COMMIT_LOW_BYTES` (4 GiB).
  - `wait_for_commit_headroom(i)` pausa workers extras quando o commit headroom do Windows está baixo.

## 3. Pontos Candidatos para Profiling Futuro

- Medir `COUNTS.room_wait` e `COUNTS.no_room` durante compilação fria em 16 GB de RAM (`i5-14400F + RTX 5060`).
- Medir pico de commit charge e working set durante `translate.rs` offline vs compilação em jogo.
- Avaliar reserva de headroom de VRAM na RTX 5060 (8 GB).
