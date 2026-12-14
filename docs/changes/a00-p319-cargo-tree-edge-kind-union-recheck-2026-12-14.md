# Registro de mudança — rechecagem de Cargo tree por kind (P319)

- **Data:** 14/12/2026.
- **Objetivo:** validar no Cargo pinado se somar árvores por kind preserva closure e features de testes.
- **Escopo:** clones temporários limpos do FIPS v0.5.3 (`f4a5b4a8e61e340e6be7551608109a5c399f8353`) e Freenet v0.2.177 (`725d894a545d5c80abed12f53253413d800f336f`); Cargo 1.94.1/1.95.0; `cargo metadata`/`cargo tree` offline/locked com seleção P292; revisão do método P315 e índices P292/P35/ETAPA-00/README/CHANGELOG.
- **Resultado:** FIPS combinado normal/build/dev tinha 326 chaves `name@version`; a união normal/build + dev tinha 306 e perdeu 20; cinco packages comuns diferiram em features. Freenet workspace P292 tinha 537, contra união separada de 485; 52 ausentes e 15 divergências de features. Metadata Freenet lista 19 membros; tree com exclusão P292 emitiu 18 roots. A recomendação P315 foi corrigida para obter closure/features da árvore combinada e reconciliar IDs/kinds/targets separadamente.
- **Limites:** ambas as coletas em host Windows→target Linux, não bancada Linux nativa; contagens são `name@version`, não Package IDs; Cargo tree é aproximação, não prova de unidades compiladas pelo Nextest; a reconciliação completa metadata/tree por target/kind do Freenet ainda falta. Nenhum build, script do candidato, teste ou runtime foi executado.
- **Arquitetura e snapshots:** sem mudança de arquitetura, dependência, ADR, seleção ou snapshot. P35 e Gate A00 permanecem pendentes.
- **Verificações:** `cargo metadata`/`cargo tree` foram executados com `--offline --locked` nos clones temporários e `git diff --check` passou; nenhum teste de implementação/build/script/runtime foi adicionado/executado.
