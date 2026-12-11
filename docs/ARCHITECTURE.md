# Arquitetura do VLONE

Upstream baseline: VODKA v0.5.4

O VLONE é uma camada de compatibilidade standalone para Windows x64 baseada em Direct3D 12, derivada do `larp` (Rust/Cargo, edition 2024, `rust-version = "1.88"`).

## Estrutura Principal

- `apps/larp`: Executável principal (`vodka.exe`, pacote `vodka`). Gerencia CLI (`run`, `config`, pré-aquecimento de shaders em `translate.rs`) e mods (`mods.rs`).
- `crates/`:
  - `larp-core`: Caminhos (`LARP_CACHE_DIR`, `LARP_DATA_DIR`, `LARP_GAME_DIR`), configuração e logging.
  - `larp-pe`, `larp-loader`: Leitura de PE e carregamento/patching do título Windows x64.
  - `larp-hle`: Emulação de alto nível Xbox Series / D3D12X (`d3d12x.rs`, `placement.rs`).
  - `larp-gpu`: Backend D3D12 (`host.rs`), pipelines (`pipeline.rs`, `pipeline/make.rs`, `pipeline/blobs.rs`), cache de shaders (`shader_cache.rs`), Streamline/DLSS-G (`streamline.rs`), detecção de P-cores em CPUs híbridas (`cpuclass.rs`, VLONE-001) e envio preparado (`host/sendprep.rs`).
  - `larp-shader`: Tradução de shaders e emissão DXIL.
  - `larp-formats`, `larp-pipeline`, `larp-game`, `larp-tracy`, `larp-ultrawide`, `larp-deflate`, `larp-opus`: Formatos, configurações, profiling, VI-Ultrawide, zlib e áudio Opus.
- `launcher/`: Launcher desktop (`vodka-launcher.exe`, Tauri + WebView2, incluindo `launcher/src-tauri/src/pcsetup.rs`).
- `scripts/`, `shaders/`, `third-party/`: Scripts de build/runtimes (SHA-256), shaders HLSL de substituição e dependências.
- `docs/`, `benchmarks/`, `testes/`: Documentação técnica em PT-BR, baselines e scripts de teste A/B.
