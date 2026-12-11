# Arquitetura do VLONE (Herdada do VODKA v0.5.2)

O VLONE / VODKA é uma camada de compatibilidade standalone para Windows x64 baseada em Direct3D 12, derivada do `larp` (Rust/Cargo, edition 2024, `rust-version = "1.88"`).

## Estrutura Principal

- `apps/larp`: Executável principal (`vodka.exe`, pacote `vodka` em `apps/larp/Cargo.toml`). Gerencia CLI (`run`, `config`, pré-aquecimento offline de shaders em `translate.rs`), carregamento de mods (`mods.rs`) e orquestração em tempo de execução.
- `crates/`: Bibliotecas centrais do workspace:
  - `larp-core`: Configuração (`LARP_CACHE_DIR`, `LARP_DATA_DIR`, `LARP_GAME_DIR`), caminhos e utilitários compartilhados.
  - `larp-pe`, `larp-loader`: Leitura de PE e carregamento/patching do título Windows x64.
  - `larp-hle`: Emulação de alto nível das APIs Xbox Series / D3D12X (`d3d12x.rs`, `placement.rs`, configurações).
  - `larp-gpu`: Backend D3D12 (`host.rs`), gerenciamento de pipelines/PSO (`pipeline.rs`, `pipeline/make.rs`, `pipeline/blobs.rs`), cache de shaders (`shader_cache.rs`), detecção de P-cores em CPUs híbridas (`cpuclass.rs`, VLONE-001), memória/residência, `d3d12ma`, `safecopy.rs` (AVX2) e integração Streamline/DLSS/XeSS.
  - `larp-shader`: Tradução de shaders de console e emissão DXIL (`emit/host.rs`, `emit/lower.rs`, `emit/by_hash.rs`, `emit/postfx.rs`).
  - `larp-formats`: Formatos de assets e texturas, incluindo `bcpack.rs` (SIMD AVX2).
  - `larp-pipeline`, `larp-game`, `larp-tracy`, `larp-ultrawide`, `larp-deflate`, `larp-opus`: Subsistemas de apoio (configurações do jogo, Tracy, VI-Ultrawide embutido, zlib/deflate, áudio Opus).
- `launcher/`: Launcher desktop com interface gráfica (`vodka-launcher.exe`, baseado em WebView2).
- `scripts/`: Empacotamento de release (`build-release.ps1`), publicação em mirror (`publish-mirror.ps1`) e download de runtimes com verificação SHA-256 (`get-runtimes.ps1`).
- `shaders/`: Shaders HLSL de substituição escritos à mão ou adaptados (`shaders/replace/`).
- `third-party/`: Dependências de terceiros e licenças.

## Requisitos de Compatibilidade (v0.5.2)

- Windows 10/11 x64
- CPU x86-64-v3 com AVX2
- GPU NVIDIA GeForce RTX (GPUs AMD e Intel não são suportadas)
- Direct3D 12 com Shader Model 6.6 (`D3D_SHADER_MODEL_6_6`), Resource Binding Tier 3 e suporte a waves de 32 lanes (`WaveLaneCountMax`)
- Hardware Ray Tracing (DXR) quando RT estiver ativo
