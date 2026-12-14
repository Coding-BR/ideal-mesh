# Registro de mudança — rebaseline das diferenças de archives nativos Freenet (P348)

- **Data:** 14/12/2026.
- **Objetivo:** atualizar as quatro diferenças de membros em crates Freenet citadas por P233/P347 com os acompanhamentos P234/P235/P242.
- **Resultado:** P234 reproduz byte a byte, com submódulos fixados, os archives de `lzma-sys`, `tikv-jemalloc-sys` e `zstd-sys`. P235/P242 deixam `ring@0.17.14` com 106 arquivos `pregenerated/` extras sem recibo de publicação que prove a origem; a geração declarada no `build.rs` é hipótese forte. Os quatro `build.rs` coincidem com seus pins conforme P347.
- **Consequência:** P35 deve registrar o checksum do `.crate` de `ring` e declarar se a aceitação exige apenas o archive pinado ou também a reprodução dos membros a partir do commit. O segundo critério segue aberto.
- **Fontes:** [relatório P348](../analysis/A00-P348-FREENET-NATIVE-ARCHIVE-FOLLOWUP-2026-12-14.md), [P234](../analysis/A00-P234-SUBMODULE-CARGO-ARCHIVE-RECONCILIATION-2026-12-13.md), [P235](../analysis/A00-P235-RESIDUAL-CARGO-ARCHIVE-MEMBERSHIP-2026-12-13.md), [P242](../analysis/A00-P242-RING-0.17.14-PUBLICATION-PATH-2026-12-13.md), [P347](../analysis/A00-P347-FREENET-BUILD-SCRIPT-SOURCE-CROSSWALK-2026-12-14.md).
- **Verificações:** leitura de relatórios/CSVs existentes; `git diff --check`. Nenhum build, teste ou script de candidato.
- **Arquitetura:** sem mudança; nenhum código, dependência, snapshot ou ADR alterado. Gate A00 permanece pendente.
