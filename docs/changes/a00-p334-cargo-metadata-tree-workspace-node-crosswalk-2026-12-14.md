# Registro de mudança — crosswalk de nós Cargo metadata/tree (P334)

- **Data:** 14/12/2026.
- **Escopo:** recontar nós do metadata/tree na seleção Freenet P292/Linux e identificar os pais diretos dos nós metadata-only.
- **Resultado:** 571 nós `resolve` no metadata e 534 chaves `name@version` no tree; 37 aparecem só no metadata, todos por arestas `normal` em `resolve`. O workspace metadata tem 19 membros padrão; tree seleciona 18 roots com `--exclude freenet-ping-types`. A diferença não está explicada; seleção de roots sozinha não basta.
- **Verificações:** `cargo metadata` e `cargo tree` offline/locked no container P321, checkout/cache somente leitura; `git diff --check` passou. Sem build, teste, Nextest ou runtime.
- **Arquitetura:** sem mudança; sem alteração de código, dependências, snapshots ou ADRs.
