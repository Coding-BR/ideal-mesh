# Registro de mudança — crosswalk source/archive dos build scripts Freenet (P347)

- **Data:** 14/12/2026.
- **Objetivo:** fechar a proveniência dos build scripts do perfil Freenet P217 no pin `v0.2.177`.
- **Escopo:** 55 entrypoints de dependências no grafo normal/build, root `crates/core/build.rs`, archives P219, índice P233, pins P231 e comparação P345.
- **Resultado:** P233 lista 51 scripts (49 byte a byte, dois normalizados); os quatro ausentes foram conferidos diretamente: `object`/`redb` byte a byte e `serde`/`serde_core` após normalização LF. Crosswalk total 55/55. P219 registra 402/402 hashes de archives coincidentes. O script root confirma probes Git, overrides de versão/dirty e timestamp via `SOURCE_DATE_EPOCH`.
- **Limites:** status agregado P233 mantém diferenças em outros membros de quatro crates e falhas de empacotamento em `object`, `redb`, `serde` e `serde_core`. A triagem lexical não prova comportamento offline ou segurança dinâmica; P35 permanece não aceito.
- **Fontes:** [relatório P347](../analysis/A00-P347-FREENET-BUILD-SCRIPT-SOURCE-CROSSWALK-2026-12-14.md), [P217](../analysis/A00-P217-FREENET-NATIVE-LINUX-SBOM-REPRODUCIBLE-2026-12-13.md), [P219](../analysis/A00-P219-CARGO-ARCHIVE-CHECKSUM-VERIFICATION-2026-12-13.md), [P231](../analysis/A00-P231-CARGO-ARCHIVE-SOURCE-PINS-2026-12-13.md), [P233](../analysis/A00-P233-CARGO-UPSTREAM-CONTENT-COMPARISON-2026-12-13.md), [P345](../analysis/A00-P345-SERDE-BUILD-SCRIPT-PIN-COMPARISON-2026-12-14.md).
- **Verificações:** leitura read-only de manifests/archives e sources pinados; `git diff --check`. Nenhum build, teste ou script de candidato.
- **Arquitetura:** sem mudança; nenhum código, dependência, snapshot ou ADR alterado. Gate A00 permanece pendente.
