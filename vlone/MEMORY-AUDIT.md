# VLONE Memory Audit (v0.5.2 Baseline)

This document records the existing v0.5.2 memory-management mechanisms before any VLONE optimizations are attempted.

## 1. Pipeline Blob Writer Queue & Condvar Backpressure

- **Location:** `crates/larp-gpu/src/pipeline/blobs.rs:804-895`
- **Mechanism:**
  - `queue_cap(headroom)` (`blobs.rs:807-809`) computes `(h / 8).clamp(QUEUE_FLOOR, QUEUE_CAP)` from `crate::host::available_commit_headroom()` (`crates/larp-gpu/src/host.rs:610`), capping at `QUEUE_CAP` (256 MiB per v0.5.2 changelog).
  - `queue()` (`blobs.rs:877-895`) acquires `len` bytes from `QUEUED_BYTES` with `room_patience()`.
  - Worker threads (`waits_for_room()`, `blobs.rs:795-797`) block on a Condvar up to `ROOM_PATIENCE`; title threads use `Duration::ZERO` and drop the blob if full (incrementing `COUNTS.no_room` and logging once).
  - Writer threads (`writer_count(logical)`, `blobs.rs:841-843`) are clamped to `(logical / 4).clamp(2, 4)` (3–4 writers on an i5-14400F).

## 2. Commit Headroom Throttling for Pipeline Compilation

- **Location:** `crates/larp-gpu/src/pipeline/make.rs:1482-1493, 1821` and `crates/larp-gpu/src/pipeline.rs:1083`
- **Mechanism:**
  - `effective_compile_slots(max_threads, commit_headroom)` scales down active compilation workers as `available_commit_headroom()` drops.
  - `wait_for_commit_headroom(i)` throttles bulk compile workers when Windows commit headroom is low.

## 3. Candidate Profiling Points (No Changes Yet)

- Measure `COUNTS.room_wait` and `COUNTS.no_room` during cold shader/pipeline compilation on 16 GB RAM (i5-14400F + RTX 5060).
- Profile peak commit charge and working set during `translate.rs` offline pre-warming vs in-game compilation.
- Profile VRAM headroom reservation in `larp-gpu` on 8 GB RTX 5060.
