# A00 P182 — isolamento de teste do tracker de versão Freenet

- **Data:** 12/12/2026
- **Objetivo:** revisar o PR Freenet #6809 no baseline `v0.2.177`.
- **Escopo:** `VersionTracker`, estado global, teste de handshake para o caminho de auto-update e corrida irmã no flag de incompatibilidade.
- **Resultado:** testes de contagem agora usam instâncias privadas; produção preserva um único singleton, o mesmo mutex e as mesmas regras de contagem. Um teste novo cria concorrência explicitamente e outro verifica handshake → getter consumido pelo auto-update.
- **Risco residual:** issue aberta #6810 documenta interferência entre `test_version_mismatch_flag` e `test_mismatch_generation_increments`, que limpam/sinalizam um `AtomicBool` global sem serialização. É uma possível falha de `cargo test` paralelo, não um defeito de runtime demonstrado.
- **Verificação:** fonte e testes-fonte lidos; nada executado. PR declara mutation checks/clippy e 29 checks no merge; o job também sinaliza regressão de benchmark estendido sem detalhes públicos disponíveis.
- **Decisão:** nenhuma nota muda; matriz N/D e Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** [A00-P182-FREENET-VERSION-TRACKER-TEST-ISOLATION-REVIEW-2026-12-12.md](../analysis/A00-P182-FREENET-VERSION-TRACKER-TEST-ISOLATION-REVIEW-2026-12-12.md).
