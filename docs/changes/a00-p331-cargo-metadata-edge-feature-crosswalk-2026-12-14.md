# Registro de mudança — crosswalk de deltas de features Cargo (P331)

- **Data:** 14/12/2026.
- **Escopo:** fechar parte da proveniência dos deltas P326/P329/P330 no Freenet `v0.2.177`, cruzando `resolve.nodes[].deps`, manifests pinados e árvores inversas `--target all`.
- **Resultado:** `phc/alloc` explica `base64ct/alloc` em metadata; `portable-atomic-util` pede `portable-atomic/require-cas`; `schemars@0.9.0` e `@1.2.1` pedem `serde_json/alloc` em ramos ausentes do tree. As declarações de `bytes`/`futures-core` não têm aresta de entrada demonstrada. `tinystr` só declara serde_json em dev. As referências fracas de `wasmtime-environ` e `serde_with` não explicam features ausentes do tree; a origem metadata de `time/serde-well-known` segue aberta.
- **Verificações:** metadata e árvores inversas offline/locked em container read-only e sem rede; hashes dos archives conferidos com `Cargo.lock`; `git diff --check` passou. Nenhum build, teste, Nextest ou runtime foi executado.
- **Arquitetura:** sem mudança; sem alteração de código, dependências, snapshots ou ADRs.
