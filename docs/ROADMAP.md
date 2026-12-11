# Roadmap do VLONE

Upstream baseline: VODKA v0.5.4

1. **Fase 1 — Baseline oficial `v0.5.4`:** Medir o VODKA `v0.5.4` original na máquina de referência (`i5-14400F + RTX 5060 + 16 GB`) com Frame Generation desligado.
2. **Fase 2 — Validação A/B do VLONE-001:** Testar `testes/teste-001-perfil-12t.ps1` (env) e o binário `VLONE-001` (`vlone-build\v0.5.4\vodka.exe`) comparando áudio, stuttering, FPS médio e 1% low.
3. **Fase 3 — VLONE-002 (Memória e Compilação em 16 GB):** Ajustar limites adaptativos de compilação/memória se necessário, sem saturar RAM física ou pagefile.
4. **Fase 4 — Meta Principal:** Alcançar **30 FPS nativos, estáveis e sustentados** (sem Frame Generation).
5. **Fase 5 — Avaliação de Frame Generation:** Testar DLSS Super Resolution, DLSS Frame Generation nativo (RTX 50) e NVIDIA Reflex separadamente.
