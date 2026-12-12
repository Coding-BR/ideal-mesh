# A00 P159 — gate de consistência do atlas no CI

- **Data:** 12/12/2026
- **Objetivo e escopo:** confirmar se o CI detecta quando `architecture/atlas.html` fica desatualizado em relação aos snapshots e template.
- **Achado:** no run #139, `cargo run --locked -p mesh-architecture -- atlas` apenas gerava o arquivo; nem o comando nem o workflow comparavam o resultado à cópia versionada. Não foi constatada divergência real.
- **Mudança:** acrescentado `git diff --exit-code -- architecture/atlas.html` após a geração no workflow; relatório em [`A00-P159-GOVERNANCE-ATLAS-CI-DRIFT-GUARD-2026-12-12`](../analysis/A00-P159-GOVERNANCE-ATLAS-CI-DRIFT-GUARD-2026-12-12.md).
- **Validação:** CI pós-push pendente; nenhum teste/build foi iniciado localmente.
- **Limites:** guarda somente o HTML gerado; não valida semântica da arquitetura ou runtime upstream.
- **Decisão:** sem mudança de pontuação ou adoção; gate A00 pendente.
- **Arquitetura e snapshots:** sem mudança.
