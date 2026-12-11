# VLONE Shader & Pipeline Cache Policy

VODKA v0.5.2 preserves shader caches from `v0.5.0` and `v0.5.1` without full recompilation. VLONE must maintain this behavior.

## Cache Locations

- Default cache root: `%LOCALAPPDATA%\larp\cache` (overridable via `LARP_CACHE_DIR`).
- Shader cache subdirectory: `LARP_CACHE_DIR/shaders` (configured in `apps/larp/src/run.rs:33` and `apps/larp/src/translate.rs:929`).
- Note: The cache directory name `larp` is inherited and must NOT be renamed to `vlone` without an explicit migration path, as doing so would orphan existing caches.

## Cache Key & Hash Sensitivity

- `crates/larp-gpu/src/shader_cache.rs:174` hashes `larp_shader::sources()` together with `include_str!("shader_cache.rs")`. Any edit to `shader_cache.rs` or `larp-shader` source files invalidates the shader cache!
- Post-processing toggles (`DepthOfField`, `Vignette`, `DarkEdges`, `HeatHaze`) in `crates/larp-hle/src/settings.rs:273-276` key only the affected programs.
- **Rule:** Do NOT rename `"vodka"` / `"larp"` identifiers that feed cache paths, keys, or hashes. Do NOT modify `shader_cache.rs` or `larp-shader` sources for purely cosmetic/textual changes.
