# Política de Cache de Shaders e Pipelines do VLONE

O VODKA v0.5.2 preserva caches de shaders das versões `v0.5.0` e `v0.5.1` sem recompilação completa. O VLONE mantém exatamente esse comportamento.

## Caminhos de Cache

- Raiz padrão do cache: `%LOCALAPPDATA%\larp\cache` (configurável via `LARP_CACHE_DIR`).
- Subdiretório de shaders: `LARP_CACHE_DIR/shaders` (definido em `apps/larp/src/run.rs:33` e `apps/larp/src/translate.rs:929`).
- **Atenção:** O nome `larp` no diretório de cache é herdado e **não** deve ser renomeado para `vlone` sem migração explícita, para não invalidar caches existentes.

## Sensibilidade de Chaves e Hashes

- `crates/larp-gpu/src/shader_cache.rs:174` calcula o hash usando `larp_shader::sources()` junto com `include_str!("shader_cache.rs")`. Qualquer edição em `shader_cache.rs` ou nos arquivos de `larp-shader` invalida o cache de shaders.
- Os toggles de pós-processamento (`DepthOfField`, `Vignette`, `DarkEdges`, `HeatHaze`) em `crates/larp-hle/src/settings.rs:273-276` alteram a chave apenas dos programas afetados.
- **Regra:** Não renomear identificadores `"vodka"` / `"larp"` que alimentam caminhos, chaves ou hashes de cache. Não alterar `shader_cache.rs` nem `larp-shader` por motivos puramente cosméticos.
