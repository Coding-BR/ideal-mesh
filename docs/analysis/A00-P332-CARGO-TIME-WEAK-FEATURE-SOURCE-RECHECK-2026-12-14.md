# A00 P332 — rechecagem da origem de `time/serde-well-known`

Data: 14/12/2026. **Leitura de `cargo metadata`, manifests e árvore inversa no pin Freenet; sem build, teste, Nextest ou runtime.**

## Pergunta, escopo e critério

P331 deixou `time@0.3.47/serde-well-known` sem origem demonstrada. P332 verifica se a única declaração fraca previamente encontrada, `serde_with/std → time_0_3?/serde-well-known`, tem a dependência opcional ativada na mesma seleção. O critério é encontrar uma feature ou declaração efetivamente habilitada que ative `serde_with/time_0_3` e aponte para `time/serde-well-known`; uma referência fraca isolada não basta.

- **Pin:** Freenet `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`.
- **Cargo:** `1.95.0`, imagem `rust:1.95.0-bookworm`, digest `sha256:6258907abe69656e41cd992e0b705cdcfabcbbe3db374f92ed2d47121282d4a1`.
- **Perfil:** metadata sem `--filter-platform` e tree `--target all`, mesmas features do diagnóstico P326. SHA-256: metadata `2884A4F7A0F7393F1FB7BEA95B7BE2A8522704E301131471F616879E01C752C4`; tree `99A6A4F7A0F7393F1FB7BEA95B7BE2A8522704E301131471F616879E01C752C4`.
- **Isolamento:** consulta Cargo offline/locked; checkout e cache somente para leitura; container sem rede e raiz somente leitura.

## Evidência

1. O metadata completo tem 824 packages/nodes. O nó `serde_with@3.25.0` resolve somente `alloc,default,macros,std`; **`time_0_3` não está entre suas features resolvidas**. Seu manifest define `time_0_3 = ["dep:time_0_3"]` e declara `time_0_3` opcional. Nenhuma dependência listada no metadata pede `serde_with/time_0_3`.
2. A busca nos `Cargo.toml` do checkout Freenet e no cache registry consultado (que contém `serde_with@3.25.0` e `time@0.3.47` do pin) encontrou `time_0_3` somente no manifest de `serde_with`; os manifests de `time` definem a feature `serde-well-known`. Nenhum outro manifest do conjunto consultado declara a ativação de `serde_with/time_0_3` ou pede diretamente `time/serde-well-known`.
3. A única declaração de feature de dependente que encaminha `serde-well-known` no metadata é `serde_with/std`, com a referência fraca `time_0_3?/serde-well-known`; `time` também define uma feature própria com esse nome. Cargo documenta que a sintaxe `?/` só propaga a feature se outra coisa já ativou aquela dependência opcional; a referência, sozinha, não a ativa. [Cargo Book — features](https://doc.rust-lang.org/cargo/reference/features.html).
4. `resolve.nodes[].deps` lista a relação opcional `serde_with → time` no metadata, mas essa lista, sem prova de ativação, não substitui as features resolvidas. A árvore inversa de `time@0.3.47` contém `cookie`, `tracing-appender` e `zip`, sem `serde_with`; os manifests desses caminhos não pedem `serde-well-known`.
5. Ainda assim, `resolve.nodes[].features` registra `serde,serde-well-known` para `time@0.3.47`, enquanto a árvore registra `alloc,formatting,macros,parsing,std,wasm-bindgen`. A cascata `time/serde-well-known → time/serde → deranged/serde,time-macros/serde` segue confirmada por P330.

## Conclusão e limite

O candidato específico `serde_with/std → time_0_3?/serde-well-known` não fecha a origem: não há evidência de ativação de `serde_with/time_0_3` no nó metadata, nas dependências dos packages consultados ou na árvore selecionada. Não há outro pedido direto encontrado nos manifests pinados/cacheados. O delta continua sem proveniência demonstrada; P332 não o classifica como bug do Cargo nem escolhe metadata ou `cargo tree` como definição universal de `resolved_features`.

Próximo passo: conferir o escopo de seleção de `cargo metadata` versus os roots/exclusões do tree e rastrear a origem do feature extra sem atribuí-la a uma aresta opcional apenas porque ela aparece na lista `deps`.

## Estado

Foram feitas consultas `cargo metadata` e `cargo tree` offline/locked e leitura estática de manifests. Nenhum build, teste, Nextest, runtime, código ou dependência foi alterado. Snapshot, ADR e arquitetura permanecem sem mudança; P35 e Gate A00 seguem pendentes.
