# Registro de mudança — crosswalk source/archive dos build scripts FIPS (P346)

- **Data:** 14/12/2026.
- **Objetivo:** conferir a cobertura de source provenance dos 43 scripts inventariados por P344.
- **Escopo:** entrypoints de dependências no grafo normal/build FIPS P218; comparação por arquivo P233 e reconciliação de dois arquivos em P345.
- **Resultado:** 41/41 scripts listados em P233 correspondem ao source (39 byte a byte, dois após normalização CRLF/LF); `serde` e `serde_core` foram comparados em P345 e também correspondem após normalização LF. Diferenças agregadas de três crates e as falhas de empacotamento dos dois crates serde permanecem no nível do pacote.
- **Decisão:** fechar o crosswalk dos entrypoints; não declarar os crates completos nem P35 aceitos.
- **Fontes:** [relatório P346](../analysis/A00-P346-FIPS-BUILD-SCRIPT-SOURCE-CROSSWALK-2026-12-14.md), [P233](../analysis/A00-P233-CARGO-UPSTREAM-CONTENT-COMPARISON-2026-12-13.md), [P345](../analysis/A00-P345-SERDE-BUILD-SCRIPT-PIN-COMPARISON-2026-12-14.md).
- **Verificações:** agregação read-only dos registros de P233 e P345; `git diff --check`. Sem build, teste ou execução de candidato.
- **Arquitetura:** sem mudança; sem código, dependência, snapshot ou ADR. Gate A00 permanece pendente.
