# VLONE Architecture (Inherited from VODKA v0.5.2)

VODKA / VLONE is a standalone Windows x64 compatibility layer based on Direct3D 12, derived from `larp` (Rust/Cargo, edition 2024, `rust-version = "1.88"`).

## Top-Level Layout

- `apps/larp`: Main executable (`vodka.exe`, package name `vodka` in `apps/larp/Cargo.toml`). Handles CLI (`run`, `config`, offline shader pre-warming in `translate.rs`), mod loading (`mods.rs`), and runtime orchestration.
- `crates/`: Core workspace libraries:
  - `larp-core`: Configuration (`LARP_CACHE_DIR`, `LARP_DATA_DIR`, `LARP_GAME_DIR`), paths, shared utilities.
  - `larp-pe`, `larp-loader`: PE parsing and Windows x64 title loading/patching.
  - `larp-hle`: High-level emulation of Xbox Series / D3D12X APIs (`d3d12x.rs`, settings).
  - `larp-gpu`: D3D12 host backend (`host.rs`), pipeline/PSO management (`pipeline.rs`, `pipeline/make.rs`, `pipeline/blobs.rs`), shader cache (`shader_cache.rs`), memory/residency, `d3d12ma`, `safecopy.rs` (AVX2), Streamline/DLSS/XeSS integration.
  - `larp-shader`: Console shader translation & DXIL emission (`emit/host.rs`, `emit/lower.rs`, `emit/by_hash.rs`, `emit/postfx.rs`).
  - `larp-formats`: Asset/texture formats including `bcpack.rs` (AVX2 SIMD).
  - `larp-pipeline`, `larp-game`, `larp-tracy`, `larp-ultrawide`, `larp-deflate`, `larp-opus`: Supporting subsystems (game settings, Tracy profiling, built-in VI-Ultrawide, zlib/deflate, Opus audio).
- `launcher/`: Desktop GUI launcher (`vodka-launcher.exe`, WebView2-based).
- `scripts/`: Build, release packaging (`build-release.ps1`), mirror publishing (`publish-mirror.ps1`), and SHA-256-verified runtime downloader (`get-runtimes.ps1`).
- `shaders/`: Hand-written / adapted HLSL replacement shaders (`shaders/replace/`).
- `third-party/`: Third-party dependencies and licenses.

## Compatibility Requirements (v0.5.2)

- Windows 10/11 x64
- CPU: x86-64-v3 with AVX2
- GPU: NVIDIA GeForce RTX (AMD and Intel GPUs are not supported)
- Direct3D 12 with Shader Model 6.6 (`D3D_SHADER_MODEL_6_6`), Resource Binding Tier 3, and 32-lane wave support (`WaveLaneCountMax`)
- Hardware Ray Tracing (DXR) when RT is used
