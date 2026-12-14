# Registro de mudança — features Cargo do perfil P292 (P326)

- **Data:** 14/12/2026.
- **Escopo:** Freenet `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`; Cargo 1.95.0 em container Linux/WSL2, imagem fixada por digest; cache e clone somente leitura, rede desativada.
- **Resultado:** `cargo tree -f "{p} {f}"` gerou 534 chaves `name@version`; em 16 havia mais de uma lista por ocorrência. A união por pacote diverge do metadata Linux em 25/534 chaves, sempre com features extras no metadata. `--no-dedupe` e remover a exclusão não alteraram a contagem; diagnóstico `--target all` reduziu as diferenças para 10, sem zerá-las.
- **Decisão:** não declarar a origem de `resolved_features` resolvida. Features solicitadas, saída observada da árvore e `resolve.nodes[].features` continuam proveniências distintas até explicar as diferenças.
- **Arquitetura e snapshots:** sem mudança de código, dependências, candidato, ADR, snapshot ou formato normativo.
- **Verificações:** somente `cargo tree`/`cargo metadata` offline e locked; `git diff --check` passou. Nenhum build, teste ou Nextest foi executado.
