# VLONE Baseline (VODKA v0.5.2)

## Reference Machine

- **CPU:** Intel Core i5-14400F
- **GPU:** NVIDIA GeForce RTX 5060
- **RAM:** 16 GB
- **OS:** Windows 10/11 x64

## Baseline Build Result

- **Command:** `cargo build --release --manifest-path c:\Users\Administrador\Downloads\vlone\vlone-src\Cargo.toml`
- **Status:** Success (exit code 0)
- **Duration:** 5m 23s
- **Toolchain:** `cargo 1.100.1`
- **Warnings:** Non-blocking deprecation warnings (`Atomic::fetch_update` -> `try_update` in `larp-loader`, `larp-gpu`, `larp-hle`) and 3 manifest lint warnings (`windows-core`, `larp-ultrawide` lints inheritance, `larp-loader` unused `larp-tracy`).

## Measurement Methodology

- **Game FPS (native, Frame Generation OFF):** PresentMon (or `F9` overlay CSV/log), targeting **>= 30 FPS native sustained**.
- **RAM / Commit Charge & VRAM Peak:** Windows Task Manager / Performance Counters / `F9` overlay.
- **Launcher Performance:** Measured separately from game rendering FPS.

## Baseline Comparison Table (A: VODKA v0.5.2 Original vs B: VLONE)

| Metric | A: VODKA v0.5.2 (Original) | B: VLONE (v0.5.2 Base) | Notes |
| --- | --- | --- | --- |
| 1. Launcher performance | *Pending — requires user run* | *Pending* | UI responsiveness, startup time |
| 2. Game performance (Native FPS, FG OFF) | *Pending — requires user run* | *Pending* | Target: >= 30 FPS native sustained |
| 3. Shader compilation time | *Pending — requires user run* | *Pending* | Offline `Prepare Shaders` / cold |
| 4. Loading time | *Pending — requires user run* | *Pending* | Title launch to playable |
| 5. Warm-cache performance | *Pending — requires user run* | *Pending* | Median FPS, 1% low, peak RAM/VRAM |
| 6. Cold-cache performance | *Pending — requires user run* | *Pending* | Peak RAM/commit, stutter, compile |
