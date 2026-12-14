# A00 P319 — rechecagem da união de árvores Cargo por kind

Data: 14/12/2026. **Resolução estática nos commits FIPS/Freenet fixados com seus Cargos declarados; nenhum build, script do candidato ou teste foi executado.**

## Objetivo, escopo, risco e aceite

- **Objetivo:** verificar nos Cargos fixados se a recomendação P315 de juntar árvores `normal,build` e `dev` preserva a closure e as features de perfis de teste.
- **Escopo:** FIPS `v0.5.3` / `f4a5b4a8e61e340e6be7551608109a5c399f8353` com Cargo 1.94.1; Freenet `v0.2.177` / `725d894a545d5c80abed12f53253413d800f336f` com Cargo 1.95.0; `cargo metadata` e `cargo tree` offline/locked, alvo declarado `x86_64-unknown-linux-gnu`.
- **Risco:** uma coleta por kind pode parecer completa após unir listas de pacotes, mas perder dependências transitivas e features dos dev-dependencies; coletar Linux em host Windows também pode contaminar o perfil de host.
- **Aceite:** decidir se a união proposta pode ser usada como grafo de testes, contar lacunas e registrar os limites dessa consulta cruzada.

## Ambiente e comandos

Foram criados clones descartáveis limpos dos dois pins. O checkout FIPS preexistente estava em outro commit e tinha 1.957 entradas removidas no status; ele foi preservado intacto. As toolchains 1.94.1 e 1.95.0 já estavam instaladas. Host das duas coletas: Windows x86_64; alvo solicitado: Linux x86_64. SHA-256 dos bytes do `Cargo.lock` FIPS no clone: `aec140884fa4c7cd956dd91af13903e2442c4855d1d510c1ca5a995d0efc48f2`.

Comandos de resolução (equivalentes a `rustup run 1.94.1 cargo ...`):

```text
cargo metadata --offline --locked --manifest-path Cargo.toml --format-version 1 --filter-platform x86_64-unknown-linux-gnu
cargo tree --offline --locked --manifest-path Cargo.toml --target x86_64-unknown-linux-gnu --edges normal,build,dev --prefix depth --format "{p} {f}" --no-dedupe --color never
cargo tree ... --edges normal,build ...
cargo tree ... --edges dev ...
```

No Freenet, metadata e as três árvores usaram também `--no-default-features --features trace,websocket,redb,wasmtime-backend,testing,freenet/quic-panic-injection,freenet/test-network`; a árvore recebeu `--workspace --exclude freenet-ping-types`. Na FIPS, os comandos usaram features default, pois `default=[]` no pin.

## Resultados comparáveis

As contagens da árvore são chaves únicas `name@version` extraídas da saída deduplicada, não Package IDs. FIPS metadata retornou 392 packages/resolution nodes, um membro workspace e 788 entradas de features. Freenet metadata retornou 571 packages/nodes e 19 membros workspace; sua árvore com a exclusão P292 selecionou 18 roots.

| Pin/perfil | Árvore combinada `normal,build,dev` | Separadas `normal,build` + `dev` | União separada | Ausentes da união | Features diferentes vs. combinada |
|---|---:|---:|---:|---:|---:|
| FIPS 0.5.3, defaults | 326 | 304 + 4 | 306 | **20** | **5** |
| Freenet 0.2.177, workspace P292 | 537 | 475 + 50 | 485 | **52** | **15** |

A árvore FIPS combinada inclui `tokio/test-util`, ausente em `normal,build`, além de `serde_core/alloc`, `itertools/default` e `crossbeam-utils/default`. No Freenet, exemplos de diferenças são `hyper/http2`, `toml_datetime/default`, `simd-adler32/std` e `opentelemetry/testing`. Logo, não se deve construir o perfil de teste apenas somando nós/arestas de árvores filtradas por kind. O filtro `dev` mostra arestas dev, mas não a closure normal/build dos crates alcançados por essas arestas. Esses são grafos amplos de manifest/workspace; não provam exatamente os targets que Nextest compilou.

## `cargo metadata` pode ajudar, com ressalvas ainda abertas

Na FIPS, ao projetar por `name@version`, a árvore combinada teve 748 pares de arestas e metadata retornou 925 pares tipados. Um par da árvore (`libloading@0.8.9 > windows-link@0.2.1`) não apareceu no mapa filtrado ao alvo Linux, e 11 pares tinham mais de um kind ou target declarado. O par `windows-link` é compatível com host Windows versus alvo Linux; não descreve a bancada Linux nativa. No Freenet, metadata não aplica a exclusão `freenet-ping-types`: lista 19 membros, enquanto tree respeitando o comando do teste tem 18 roots. Os mapas por edge kind/target do Freenet ainda não foram cruzados.

Assim, a evidência dos dois pins favorece uma única árvore com todos os kinds pedidos para preservar closure/features, usando Package IDs/`dep_kinds` de metadata como fonte de identidade/tipagem somente após cruzar pares observados. Porém, não foi demonstrado que `--filter-platform` e `dep_kinds[].target` isolam o target selecionado quando o host é diferente, nem como projetar com segurança o `--exclude` Freenet. Pares com vários kinds/targets precisam de resolução explícita; copiar todos os valores de metadata para o sidecar pode superdeclarar relações fora do alvo.

## Mudança necessária em P315 e próximo passo

Retirar a recomendação de unir **closures** de árvores separadas por kind. Para P35, primeiro coletar a visão combinada do perfil e suas features sob as mesmas raízes, exclusions, alvo e flags da suite. Usar as árvores por kind apenas como investigação de relações, não como catálogo completo. Para sidecar tipado, cruzar o grafo combinado com IDs/kinds/targets de metadata e falhar ou marcar a ambiguidade quando source/target não puder ser resolvido — não inventar classe de aresta.

Freenet `--workspace --exclude freenet-ping-types` agora foi consultado sob Cargo 1.95.0 e os flags P292; a seleção de 18 roots funciona, mas a projeção metadata `dep_kinds` ainda não foi reconciliada contra essas closures. Antes de aceitar o collector, repetir a reconciliação de target/host num Linux x86_64 nativo com os Cargos fixados, registrar filtros/roots e features por pacote, e cobrir package/target duplicados. P35 e Gate A00 seguem pendentes. [P315 — desenho inicial](A00-P315-CARGO-METADATA-WORKSPACE-DEV-GRAPH-DESIGN-2026-12-14.md) · [P318 — contrato de features](A00-P318-SBOM-WORKSPACE-FEATURE-PROVENANCE-GAP-2026-12-14.md) · [P35 — matriz de bancada](A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md).

## Adendo P320 — reconciliação de kinds em host Windows→Linux

P320 completou parcialmente a comparação Freenet que ficou aberta aqui: com os flags P292, todos os 1.690 pares source→dependency→kind da árvore combinada foram encontrados na união de `cargo metadata --filter-platform host-tuple` e `cargo metadata --filter-platform x86_64-unknown-linux-gnu`; zero pares/kinds ficaram sem correspondência e não houve colisão `name@version`. A divisão foi 6 arestas somente no host, 70 somente no Linux e 1.614 em ambos. Persistem 31 pares selecionados com múltiplas declarações metadata e 16 grupos par+kind da árvore com múltiplos predicates `target` (23 no metadata host+Linux inteiro); P320 não avaliou cada cfg nem substitui a coleta nativa Linux. [P320](A00-P320-CARGO-TREE-METADATA-EDGE-KIND-RECONCILIATION-2026-12-14.md). Sem build/teste.
