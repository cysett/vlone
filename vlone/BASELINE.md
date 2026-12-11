# Baseline do VLONE (VODKA v0.5.2)

## Máquina de Referência

- **CPU:** Intel Core i5-14400F
- **GPU:** NVIDIA GeForce RTX 5060
- **RAM:** 16 GB
- **SO:** Windows 10/11 x64

## Resultado do Build de Baseline

- **Comando:** `cargo build --release`
- **Status:** Sucesso (código `0`)
- **Duração:** 5m 23s
- **Toolchain:** `cargo 1.100.1`

## Metodologia de Medição

- **FPS do Jogo (nativo, Frame Generation DESLIGADO):** PresentMon / overlay `F9`, meta de **>= 30 FPS nativos e sustentados**.
- **RAM / Commit Charge e Pico de VRAM:** Gerenciador de Tarefas / Contadores de Desempenho / overlay `F9`.
- **Desempenho do Launcher:** Medido separadamente do FPS de renderização do jogo.

## Tabela Comparativa (A: VODKA v0.5.2 Original vs B: VLONE)

| Indicador | A: VODKA v0.5.2 (Original) | B: VLONE (Otimizado) | Observações |
| --- | --- | --- | --- |
| 1. Desempenho do launcher | *Funcional* | *Pendente* | Responsividade da UI e tempo de abertura |
| 2. Desempenho do jogo (FPS nativo, FG OFF) | **~20 FPS** (áudio picotando + stuttering) | *Pendente* | Meta: >= 30 FPS nativos sustentados |
| 3. Tempo de compilação de shaders | *Não cronometrado* | *Pendente* | `Prepare Shaders` offline / frio |
| 4. Tempo de carregamento | *Não cronometrado* | *Pendente* | Do launch até jogável |
| 5. Desempenho com cache aquecido | **~20 FPS** (stuttering + áudio picotando) | *Pendente* | FPS mediano, 1% low, pico RAM/VRAM |
| 6. Desempenho com cache frio | *Não cronometrado* | *Pendente* | Pico de RAM/commit, stuttering, compilação |
