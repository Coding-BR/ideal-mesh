# Registro de mudança — cobertura de idle/rekey no FIPS `master` (P363)

- **Data:** 14/12/2026.
- **Objetivo:** conferir a cobertura-fonte restante para a interação idle/rekey removida pela reversão P362.
- **Fontes:** arquivos de testes `session.rs`, `rekey_answer.rs`, `node/tests/mod.rs` no SHA FIPS `b3f8910`; arquivo `idle_rekey.rs` no commit anterior à reversão `30575d7`.
- **Resultado:** o head tem testes separados para expiração idle e rekey, sem o cenário combinado removido. O teste antigo simulava dois nós no mesmo processo e não era interop entre binários versionados. A lacuna específica não demonstra defeito.
- **Arquivos afetados:** relatório P363, este registro, README, CHANGELOG, ETAPA-00, CANDIDATOS, MATRIZ e ficha FIPS.
- **Verificação:** inspeção estática de fontes e commits; `git diff --check`. Nenhum teste, build ou candidato executado.
- **Arquitetura:** sem mudança; snapshots, notas e seleção inalterados.
- **Limites:** revisão de teste-fonte parcial; pin release `v0.5.3` separado; P35 e Gate A00 pendentes.
