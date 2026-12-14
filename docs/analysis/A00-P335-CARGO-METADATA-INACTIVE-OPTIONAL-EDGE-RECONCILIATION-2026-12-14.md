# A00 P335 — reconciliação de arestas opcionais inativas no metadata

Data: 14/12/2026. **Análise estática do grafo Cargo no pin Freenet; sem build, teste, Nextest ou runtime.**

## Pergunta e base

P334 confirmou 37 nós em `resolve.nodes` que não aparecem em `cargo tree` na seleção P292/Linux. P335 testa se esses nós são alcançáveis apenas por dependências opcionais sem uma feature habilitada, conforme a informação de features que Cargo grava no metadata.

- **Pin:** Freenet `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`.
- **Cargo:** `1.95.0`, imagem `rust:1.95.0-bookworm`, digest `sha256:6258907abe69656e41cd992e0b705cdcfabcbbe3db374f92ed2d47121282d4a1`.
- **Perfil:** P292/Linux, alvo `x86_64-unknown-linux-gnu`, `--no-default-features`, features `trace,websocket,redb,wasmtime-backend,testing,freenet/quic-panic-injection,freenet/test-network`; edges `normal,build,dev`.
- **Isolamento:** metadata/tree offline e locked; checkout e cache somente leitura, container sem rede.

Há contexto upstream compatível com essa hipótese: [Cargo issue #7754](https://github.com/rust-lang/cargo/issues/7754) descreve que `cargo metadata` resolve features no nível do workspace e pode mostrar uma dependência opcional ativada por outro membro. Uma [correção recente do gerador CycloneDX](https://github.com/nissessenap/cyclonedx-rust-cargo/commit/3502aacfca912491e4121a013011214e929fd607) registra que `resolve.nodes[].deps` pode listar dependências opcionais que nenhuma feature ativa e filtra essas arestas reproduzindo a ativação a partir de `resolve.nodes[].features` e `packages[].features`. Isso é uma implementação de consumidor e contexto upstream; P335 confirma o efeito no pin testado, sem afirmar que toda versão/configuração de Cargo se comporte igual.

## Método

Para cada edge metadata, o classificador comparou o Package ID filho com as declarações `dependencies` do package pai, além de `dep_kinds.kind`, `target` e nome/alias da dependência. A partir das features habilitadas no node, expandiu recursivamente as features locais; `dep:name` e `name/feature` ativam dependências opcionais, enquanto `name?/feature` é fraca e não as ativa sozinha. Uma edge só foi removida quando as declarações compatíveis eram opcionais e nenhuma feature ativava o alias. Declarações sem correspondência foram mantidas por segurança.

Em seguida, percorreu o grafo filtrado por plataforma a partir dos 18 `workspace_default_members` usados como roots pelo tree, excluindo `freenet-ping-types`, e comparou as chaves `name@version` resultantes com as linhas do tree deduplicadas por package.

## Resultado

| Medida | Resultado |
|---|---:|
| Nós metadata antes da filtragem | 571 |
| Nós `name@version` no tree P292/Linux | 534 |
| Nós metadata-only examinados | 37 |
| Registros de aresta de entrada desses 37 nós | 41 |
| Entradas diretamente classificadas como opcionais inativas | 24 |
| Nós cujas entradas diretas eram todas opcionais inativas | 23 |
| Nós com ao menos uma entrada direta declarada ativa no metadata | 14 |
| Registros de `dep_kinds` removidos no grafo completo | 55 |
| Nós alcançáveis após a filtragem, a partir dos 18 roots | 534 |
| Só no grafo filtrado / só no tree | **0 / 0** |

Os 14 nós com alguma entrada direta declarada ativa também desaparecem do grafo alcançável: seus pais estão em ramos que dependem de uma aresta opcional inativa mais acima. Exemplos incluem `bit-vec → borsh → borsh-derive`, `serde_with → schemars`, `statrs → nalgebra → glam` e `wasmtime → wasmtime-internal-fiber`.

Dois registros do grafo não foram associados automaticamente a uma declaração por igualdade simples de nome: `fdev → prettytable-rs@0.10.0` (nome da edge `prettytable`) e `tungstenite@0.27.0 → utf-8@0.7.6` (nome da edge `utf8`). Ambos foram mantidos pelo filtro; não são nós metadata-only e não alteram a comparação final. Requisitos semver não foram usados para desempatar declarações, portanto o método é conservador e a correspondência de declarações continua separada do resultado de alcance.

## Conclusão e limite

A diferença de 37 nós entre metadata e `cargo tree` está explicada neste perfil: o metadata contém edges de dependências opcionais que não são alcançáveis pela feature set ativa; filtrá-las e recalcular o alcance reproduz exatamente os 534 nós da árvore. Isso resolve a discrepância de conjunto de pacotes, incluindo o ramo `borsh` que P327 atribuiu isoladamente.

P335 **não** valida `resolve.nodes[].features` como lista exata de features de unidades compiladas. Os deltas de features agregadas P326 (25 pacotes no perfil Linux) continuam sujeitos a feature unification, target e dev-context; P332 (`time/serde-well-known`) e P333 (`rustc-demangle/std`) ainda precisam de origem por aresta. O sidecar deve manter distinta a lista de features do metadata e a do tree até validar esse contrato. Não foi implementado parser nem escolhido um campo universal de `resolved_features`.

## Estado

Somente metadata/tree offline/locked, leitura de manifests e processamento estático de dados; nenhum build, teste, Nextest, benchmark ou runtime. Sem alteração de código, dependências, arquitetura, snapshot ou ADR. P35 e Gate A00 permanecem pendentes.

## Adendo P336 — limites da lista de features

P336 reproduz o delta de features e encontra um limite de contrato no próprio `cargo metadata`: o RFC 2957 mantém `resolve.nodes[].features` no resolver original, sem seleção equivalente a P292 para workspace/kinds/host-target. P335 continua explicando somente o conjunto de nós; a observação metadata não é convertida em features exatas do tree ou das unidades compiladas. [P336](A00-P336-CARGO-METADATA-FEATURE-OBSERVATION-SCOPE-2026-12-14.md).


## Adendo P337 — limite do unit graph

P337 confirma que Cargo pode emitir um plano de 796 unidades sem compilação e que a agregação das suas features coincide com cargo tree para P292/Linux. Isso qualifica o uso futuro de unit graph: ele descreve uma invocação planejada, não evidência de build/teste ocorrido, nem a execução exata com filtros do Nextest. [P337](A00-P337-CARGO-TEST-UNIT-GRAPH-FEATURE-OBSERVATION-2026-12-14.md).
