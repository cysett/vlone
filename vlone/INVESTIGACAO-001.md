# Investigação Técnica 001 — Áudio Picotando, 20 FPS e Stuttering

**Máquina de referência:** Intel Core i5-14400F (10C/16T: 6 P-cores / 12 threads + 4 E-cores / 4 threads), NVIDIA GeForce RTX 5060 (8 GB), 16 GB RAM, Windows 11 x64.  
**Instalação original analisada:** `C:\Users\Administrador\Downloads\vodka-win64` (VODKA `v0.5.2`).

## 1. Achados nos Logs Reais

1. **CPU híbrida tratada como CPU "grande" (`16 logical processors`):**
   - O log `C:\Users\Administrador\Downloads\vodka-win64\RTXMFG-vodka-10E4AF0A934ED953.log` registra: `i5-14400F with 16 logical processors`.
   - No modo padrão `LARP_CORES=fast` (`crates/larp-hle/src/modules/placement.rs:1-52`, `better()` em `~213`), as threads do jogo ficam presas **apenas aos P-cores** (6 núcleos / 12 threads), deixando os 4 E-cores de fora.
   - Porém, várias heurísticas do VODKA usam `std::thread::available_parallelism() <= 12` para ativar as proteções de "6 núcleos" (criadas na `v0.5.1` justamente para eliminar picote de áudio e stutter):
     - `crates/larp-hle/src/modules/placement.rs:613` (`title_priority_max()`): o limite `ABOVE_NORMAL` (+1) nas threads do jogo fica **desligado** (>12T).
     - `crates/larp-gpu/src/host.rs:5862` (`boost_mmcss_games()`): ativa MMCSS `"Games"` (tempo real) em `larp-relay`/`larp-land` em vez de `ABOVE_NORMAL`, podendo competir com o áudio.
     - `crates/larp-gpu/src/host/sendprep.rs:37` (`min_weight()`) e `:87` (`parts()`): usa `256` / `3` em vez de `512` / `2`, gerando mais submits por frame.
2. **Frame Generation ativo durante a medição de "~20 FPS":**
   - O log mostra `gameFG=1` com `MFGUnlocker.dll 1.7.3` (`2x`). Portanto, os "~20 FPS" relatados não são FPS nativo puro. Em uma RTX 5060, o DLSS-G já é nativo e o MFG-Unlocker é desnecessário.
3. **Segundo adaptador de vídeo:**
   - Há um **Parsec Virtual Display Adapter** ativo, que pode interferir na escolha de adaptador ou no `Present`.
4. **Ocorrências registradas em `%LOCALAPPDATA%\larp\data`:**
   - Crash `0xC0000005` em 06/12 (`7952987A\crashes.log`) e stall de 60 s (`stalls.log`).
   - Exceções first-chance `0xC000001D` no log do MFG (tratadas pelo próprio código, não fatais).

## 2. Hipótese (VLONE-001)

Ao fazer as heurísticas de `<= 12T` usarem a contagem de processadores lógicos da **classe mais rápida (P-cores)** em CPUs híbridas (`12` no i5-14400F em vez de `16`), as proteções de áudio e frame pacing voltam a ser ativadas automaticamente sem prejudicar CPUs homogêneas >12T.

## 3. Procedimento de Medição (A/B)

1. **Desligar Frame Generation** no launcher (medir FPS nativo real).
2. Se possível, **desativar/remover o Parsec Virtual Display** durante o teste.
3. Usar o **mesmo local/rota** no jogo, com **cache aquecido**, fazendo **2 rodadas** por configuração.
4. Pressionar **F9** e anotar: **FPS médio**, **1% low** e se o **áudio ainda picota**.
5. Comparar:
   - **A:** VODKA `v0.5.2` original.
   - **A + `teste-001-perfil-12t.ps1`:** variáveis de ambiente sem recompilar.
   - **B (`vlone-build\vodka.exe`):** build VLONE-001.
