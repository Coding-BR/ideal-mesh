# A00 P318 — proveniência de features no SBOM dev/workspace

Data: 14/12/2026. **Leitura estática do gerador e da documentação atual do Cargo; nenhum comando Cargo foi executado contra candidato e nenhum teste/build foi executado.**

## Objetivo, escopo, risco e aceite

- **Objetivo:** fechar os pontos de proveniência que P315 ainda deixa indefinidos antes de ampliar o gerador SBOM.
- **Escopo:** `tools/mesh-architecture/src/sbom.rs`, seleção P292/P314, ingestão atual em `dependency_atlas.rs` e docs oficiais `cargo metadata`/`cargo tree`.
- **Risco:** um SBOM pode ter o conjunto de pacotes esperado e ainda ocultar quais features foram unificadas entre membros do workspace; metadata de um workspace inteiro pode exceder as raízes excluídas pela suite.
- **Aceite:** distinguir inputs solicitados, resolução selecionada e features por pacote; declarar o limite entre grafo de auditoria e grafo exato de compilação; sem afirmar cobertura de cache ou suite executada.

## Limites observados no gerador

1. `cargo_metadata()` roda `cargo metadata --offline --locked --format-version 1`, sem `--features`, `--no-default-features` ou `--filter-platform`. `package_catalog()` lê nome, versão, source e Package ID para o catálogo, mas não consome `resolve.nodes[].features` nem `dep_kinds`.
2. `cargo_tree()` seleciona uma única raiz por `--package`, alvo e features, mas fixa `--edges normal,build`, `--format "{p}"` e não aceita workspace/exclusões. `parse_tree_package()` reduz cada linha a profundidade, nome e versão; `build_graph()` rejeita segunda raiz e guarda arestas sem kind/target. A identidade do grafo e PURL emitido volta a ser `name@version`; colisões são rejeitadas.
3. `bom()` anota no componente-raiz os flags de feature solicitados e o texto `normal,build; dev excluded`, mas não lista features resolvidas por dependência. Assim, mesmo que se adicione `dev` ao comando, o BOM atual não prova quais features foram unificadas nos pacotes transitivos.
4. `dependency_atlas::run()` ainda exige três perfis, como P315 já registrou; não ingere um conjunto variável de raízes workspace.
5. Os seis testes existentes em `main.rs` verificam snapshots/diff/validação estrutural; não há teste específico do parser, árvore, colisões ou saída SBOM.

## O que Cargo documenta — e o que continua sem prova

`cargo tree` oferece `--workspace`, `--exclude`, `--target`, seleção de features e kinds `normal`, `build` e `dev`. A documentação afirma que a visão do comando é próxima da feature-unified graph e que `cargo tree` é uma aproximação de `cargo test`, mas também diz que isso **não garante equivalência exata com o que Cargo compila**. P35 deve chamar o resultado de inventário/visão do grafo selecionado, não recibo do grafo de unidades compiladas. [Cargo tree — kinds, seleção e feature unification](https://doc.rust-lang.org/cargo/commands/cargo-tree.html).

`cargo metadata` expõe IDs opacos de pacote, kinds e targets por aresta, e features por nó em `resolve`; tem flags de feature e `--filter-platform`. A seleção do resolve abrange o workspace corrente; a interface documentada não oferece `--exclude`. `packages` inclui dependências ativas para a seleção resolvida, então uma chamada sem os flags de feature do perfil pode não catalogar pacotes ativados apenas por features extras do teste. [Cargo metadata — formato e flags](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html).

Os comandos públicos consultados apontam para toolchains Cargo diferentes (FIPS 1.94.1 e Freenet 1.95.0), enquanto a documentação corrente pode refletir Cargo mais novo. Compatibilidade dos flags/saídas e a relação exata da feature resolution com `--exclude` precisam de conferência no Cargo fixado antes de aceitar uma implementação. Nenhum resultado real dos pins foi comparado nesta análise.

## Ajuste necessário ao contrato P315

Antes de codificar, o formato do perfil deve separar claramente:

- **Seleção solicitada:** commit e Cargo, manifest, roots de workspace/pacotes, exclusões, alvo, `--no-default-features`, features CLI e kinds solicitados.
- **Nós/edges selecionados:** Package IDs Cargo resolvidos para refs CycloneDX; cada aresta tipada com kind e target/cfg, deduplicada por ID+kind+target. Metadata é catálogo/estrutura; a projeção de roots/exclusões deve vir da invocação que aplica a seleção da suite.
- **Features resolvidas:** conjunto por Package ID a partir da mesma resolução do `cargo tree` selecionado, separado das features pedidas na linha de comando. Não copiar `resolve.nodes[].features` de uma metadata geral como se já refletisse `--exclude`.
- **Saída e verificação:** um BOM por root real, sidecar determinístico com seleção, Package IDs, features por pacote e arestas tipadas; hash cruzado SBOM/sidecar. Validar que os componentes cobrem os IDs das closures selecionadas, que as arestas referenciam nós existentes, e que a projeção CycloneDX `dependsOn` é igual à união das arestas tipadas. Colisão não resolvida entre Package IDs e PURL deve interromper a coleta, nunca fundir pacotes silenciosamente.

Para Freenet, preservar a unificação da seleção `--workspace --exclude freenet-ping-types` ao produzir BOMs por membro; invocar cada membro isoladamente e rotular feature sets como workspace pode falsear o grafo. A lista de filtros Nextest continua sendo metadado do ensaio e não reduz a resolução de dependências Cargo. O fluxo de atlas para N BOMs permanece separado dos três perfis P217/P218.

## Próxima etapa e limites

A próxima mudança de código exige uma especificação de CLI/sidecar e testes positivos/negativos para: seleção de várias raízes e exclusões, features por pacote, edges normal/build/dev com target, packages duplicados por fonte, closure de cada root e preservação dos comandos P217/P218. A cobertura de teste SBOM não existe no momento; P35 continua sem grafo `dev` gerado. Nenhum código, dependência, snapshot, ADR ou arquitetura foi alterado; Gate A00 e aceite do host permanecem pendentes. Ver [P315 — método inicial](A00-P315-CARGO-METADATA-WORKSPACE-DEV-GRAPH-DESIGN-2026-12-14.md), [P314 — cobertura do gerador](A00-P314-P35-DEV-SBOM-GENERATOR-COVERAGE-2026-12-14.md), [P292 — perfis de teste](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md) e [P35 — bancada](A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md).
