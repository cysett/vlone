# Desempenho, Investigação e Auditoria de Memória — VLONE

Upstream baseline: VODKA v0.5.4

## 1. Diagnóstico Inicial (Máquina de Referência: i5-14400F + RTX 5060 + 16 GB)

1. **CPU híbrida tratada como CPU "grande" (`16 logical processors`):**
   - O log `RTXMFG-vodka-10E4AF0A934ED953.log` registra `i5-14400F with 16 logical processors`.
   - No modo padrão `LARP_CORES=fast` (`crates/larp-hle/src/modules/placement.rs:1-52`), o jogo roda **apenas nos P-cores** (6 núcleos / 12 threads), mas as heurísticas de `<= 12T` usavam `available_parallelism()` (`16`), desativando as proteções de áudio e frame pacing (`placement.rs:614`, `host.rs:5880`, `sendprep.rs:38, 87`).
   - **Solução aplicada (VLONE-001):** `crates/larp-gpu/src/cpuclass.rs` detecta os 12 threads dos P-cores e reativa as proteções.
2. **Medição antiga com Frame Generation ativo:**
   - O log mostrou `gameFG=1` com `MFGUnlocker.dll 1.7.3` (`2x`). Na RTX 5060, o DLSS-G é nativo e o MFG-Unlocker é desnecessário.
3. **Segundo adaptador de vídeo:**
   - Há um **Parsec Virtual Display Adapter** ativo, que pode interferir na escolha de adaptador ou no `Present`.
4. **Ocorrências registradas em `%LOCALAPPDATA%\larp\data`:**
   - Crash `0xC0000005` em 06/12 (`7952987A\crashes.log`), stall de 60 s (`stalls.log`) e exceções first-chance `0xC000001D` tratadas no log.

## 2. Metodologia de Medição (Obrigatória)

- **FPS nativo:** sempre medir com **Frame Generation DESLIGADO** (nunca contar quadros gerados como FPS nativos).
- **Testes separados:** avaliar separadamente renderização nativa, DLSS Super Resolution, DLSS Frame Generation, NVIDIA Reflex e combinações suportadas.
- **Condições idênticas:** mesmo local/rota, cache aquecido, 2 rodadas por configuração, estabilidade após 15 minutos.
- **Recomendações antes de testar:** desativar o Parsec Virtual Display durante o teste e não usar MFG-Unlocker na RTX 50.

## 3. Auditoria de Memória (Base v0.5.4) e Análise para 16 GB

- **`wait_for_commit_headroom` (`crates/larp-gpu/src/pipeline/make.rs:1518-1560`):**
  - Monitora `avail_memory_headroom()` (`ullAvailPageFile` e `ullAvailPhys`).
  - Se qualquer um cair abaixo de `COMMIT_LOW_BYTES` (**2 GiB**), reduz workers extras (`worker >= 2`, mantendo `THROTTLED_WORKERS = 2`) até ambos ultrapassarem `RESUME_BYTES` (**3 GiB**).
- **Fila de escrita de pipelines (`crates/larp-gpu/src/pipeline/blobs.rs:807-809`):**
  - `queue_cap` limita a fila a `min(256 MiB, commit_headroom / 8)` com backpressure por `Condvar`.
- **Análise para 16 GB de RAM (~11 GB livres no log):**
  - Com ~11 GiB livres, os limites de 2 GiB / 3 GiB dão margem razoável, mas em compilações pesadas de primeira execução com `LARP_CORES=fast` vale observar se `avail_memory_headroom()` oscila próximo de 2 GiB. Fica registrado como hipótese para **VLONE-002** (sem alteração de código nesta etapa).
