# Registro de mudança — comparação dos build scripts serde (P345)

- **Data:** 14/12/2026.
- **Objetivo:** comparar com o source pinado os dois `build.rs` omitidos do índice de arquivos P233.
- **Escopo:** `serde@1.0.229/build.rs` e `serde_core@1.0.229/build.rs` no commit `7fc3b4c30c94f73a96ebd1553f2b090d928fc3a8`.
- **Resultado:** P231 confirma commit/path do metadata VCS; os hashes dos archives coincidem com P219. Os dois arquivos de archive e source são idênticos após normalização LF. A comparação integral dos crates segue incompleta porque P233 não conseguiu empacotá-los devido às dependências exatas yanked.
- **Decisão:** fechar somente a proveniência desses dois arquivos. Manter o status agregado P233 e P35 sem aceite.
- **Fontes:** [relatório P345](../analysis/A00-P345-SERDE-BUILD-SCRIPT-PIN-COMPARISON-2026-12-14.md), [P219](../analysis/A00-P219-CARGO-ARCHIVE-CHECKSUM-VERIFICATION-2026-12-13.md), [P231](../analysis/A00-P231-CARGO-ARCHIVE-SOURCE-PINS-2026-12-13.md), [P233](../analysis/A00-P233-CARGO-UPSTREAM-CONTENT-COMPARISON-2026-12-13.md), [P245](../analysis/A00-P245-CARGO-LOCK-AND-YANKED-RESOLUTION-TRIAGE-2026-12-13.md).
- **Verificações:** fetch read-only dos arquivos no commit pinado e comparação de texto LF normalizado com os membros extraídos dos archives. Sem sonda, tráfego candidato, execução de script, build ou teste.
- **Arquitetura:** sem mudança; sem código, dependência, snapshot ou ADR. Gate A00 permanece pendente.
