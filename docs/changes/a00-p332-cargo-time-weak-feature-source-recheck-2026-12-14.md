# Registro de mudança — rechecagem de `time/serde-well-known` (P332)

- **Data:** 14/12/2026.
- **Escopo:** verificar se `serde_with/std → time_0_3?/serde-well-known` explica o feature extra no metadata Freenet `v0.2.177`.
- **Resultado:** `serde_with@3.25.0` não tem `time_0_3` nas features resolvidas, nenhum package pede esse feature do `serde_with` e nenhuma dependência pede diretamente `time/serde-well-known`. A referência fraca é a única declaração encontrada, mas Cargo só a propaga se a dependência opcional já estiver ativada. A feature extra de `time` segue sem origem demonstrada.
- **Verificações:** `cargo metadata`/árvore inversa offline e locked; busca nos manifests do checkout e sources Cargo do pin; leitura da regra oficial de features fracas. Nenhum build, teste, Nextest ou runtime foi executado.
- **Arquitetura:** sem mudança; sem alteração de código, dependências, snapshots ou ADRs.
