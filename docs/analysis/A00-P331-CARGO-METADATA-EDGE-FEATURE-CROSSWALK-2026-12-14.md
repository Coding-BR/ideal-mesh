# A00 P331 — crosswalk de arestas metadata e deltas de features Cargo

Data: 14/12/2026. **Consultas Cargo offline/locked e leitura estática dos manifests; sem build, teste, Nextest ou runtime.**

## Objetivo e base

P326 encontrou dez diferenças de features ao comparar a árvore Freenet `--target all` com `resolve.nodes[].features`. P327 atribuiu `syn/fold`; P328 atribuiu `ring/std` e `tinyvec/grab_spare_slice`; P329–P330 deixaram candidatos por declaração, sem saber se eram caminhos da seleção observada. P331 cruza os Package IDs e arestas que o metadata lista com os caminhos presentes na árvore inversa, e separa a evidência de manifest da seleção visível no tree.

- **Pin:** Freenet `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`.
- **Cargo:** `1.95.0`, imagem `rust:1.95.0-bookworm`, digest `sha256:6258907abe69656e41cd992e0b705cdcfabcbbe3db374f92ed2d47121282d4a1`.
- **Perfil diagnóstico:** metadata sem `--filter-platform`, SHA-256 `2884A4F7A0F7393F1FB7BEA95B7BE2A8522704E301131471F616879E01C752C4`; tree `--target all`, SHA-256 `99A6A4F7A0F7393F1FB7BEA95B7BE2A8522704E301131471F616879E01C752C4` (P326). A seleção mantém `trace,websocket,redb,wasmtime-backend,testing,freenet/quic-panic-injection,freenet/test-network` e kinds `normal,build,dev`.
- **Execução:** checkout temporário no commit acima; clone e cache Cargo montados somente para leitura, container sem rede e raiz somente leitura (`/tmp` em tmpfs). Foram consultados `cargo metadata --offline --locked`, arestas inversas de `cargo tree --offline --locked` para `serde_json@1.0.154` e `time@0.3.47`, e manifests dos archives.

## Crosswalk dos deltas

| Delta em metadata→tree | Origem observada no metadata/manifests | Caminho na árvore `--target all` | Resultado |
|---|---|---|---|
| `base64ct@1.8.3/alloc` | `phc@0.6.1` tem nó com `alloc`, aresta normal para `base64ct` e `alloc = ["base64ct/alloc"]`. `spki@0.7.3` também tem nó `alloc,std` e declara `base64ct?/alloc` por sua feature `alloc`. | O tree tem `argon2@0.6.0` e `base64ct@1.8.3` sem features; `phc` e `spki` não aparecem. | `phc/alloc` é uma origem direta do feature extra no metadata; `spki` é outra declaração fraca no ramo metadata-only. Não atribuir `alloc` ao caminho de `argon2` observado no tree. |
| `portable-atomic@1.13.1/require-cas` | `portable-atomic-util@0.2.7` tem nó com `alloc`, aresta normal não opcional para `portable-atomic` e declara `features=["require-cas"]`. | O tree seleciona `portable-atomic` pelo ramo `once_cell`, com `default,fallback`; `portable-atomic-util` não aparece. As declarações opcionais de `bytes` e `futures-core` não têm aresta de entrada correspondente no crosswalk desta seleção. | A fonte metadata é `portable-atomic-util`. As declarações de `bytes`/`futures-core` registradas em P329 não são fontes de aresta ativa demonstradas e devem sair da atribuição causal. |
| `rustc-demangle@0.1.27/std` | `wasmtime-environ@48.0.11` tem `std`, uma declaração opcional para `rustc-demangle` e `std` inclui `rustc-demangle?/std`. Metadata também mostra a aresta de `backtrace`. | O tree seleciona `rustc-demangle` por `backtrace` sem feature; `wasmtime-environ` tem `std`, mas não `demangle`. | A referência fraca de `wasmtime-environ` continua candidata para o delta metadata; o caminho não explica uma feature `std` observada no tree. A origem causal final permanece aberta. |
| `serde_json@1.0.154/alloc` | `schemars@0.9.0` e `schemars@1.2.1`, ambos com nó metadata `std`, têm arestas normais para `serde_json` e declaram `features=["alloc"]`. `tinystr@0.8.3` só declara essa feature em `dev-dependencies`. `serde_with` também declara uma referência fraca `serde_json?/alloc`. | A árvore inversa de `serde_json` mostra `tracing-subscriber` e `wasm-bindgen`; não mostra `schemars`, `tinystr` ou `serde_with`. `serde_with` não tem `json` no conjunto de features do tree. | As duas versões de `schemars` explicam pedidos `alloc` em ramos metadata-only. A declaração de `tinystr` é apenas dev e não tem aresta selecionada. A referência fraca de `serde_with` não é uma origem do caminho mostrado no tree. |
| `time@0.3.47/serde-well-known` | O nó metadata tem `serde,serde-well-known`; as arestas candidatas recebidas incluem `cookie`, `tracing-appender`, `zip` e a dependência opcional declarada por `serde_with`. `serde_with/std` contém `time_0_3?/serde-well-known`. | A árvore inversa mostra `cookie`, `tracing-appender` e `zip`, mas não `serde_with`. Os três manifests de dependência presentes na árvore pedem `std`, `formatting`, `parsing` e/ou `macros`, sem `serde-well-known`. `serde_with` não tem `time_0_3` no tree. | A origem de `time/serde-well-known` segue sem atribuição. A referência de `serde_with` em metadata, isoladamente, não demonstra ativação da dependência opcional nem causalidade no tree. |

P330 já confirma a cascata downstream `time/serde-well-known → time/serde → deranged/serde,time-macros/serde`. P331 não altera essa relação; deixa aberta a origem da feature de `time`.

## Checksum dos archives consultados

Os SHA-256 abaixo foram comparados com o checksum correspondente em `Cargo.lock` e com o `.crate` cacheado:

| Archive | SHA-256 |
|---|---|
| `phc@0.6.1` | `44dc769b75f93afdddd8c7fa12d685292ddeff1e66f7f0f3a234cf1818afe892` |
| `portable-atomic-util@0.2.7` | `c2a106d1259c23fac8e543272398ae0e3c0b8d33c88ed73d0cc71b0f1d902618` |
| `schemars@0.9.0` | `4cd191f9397d57d581cddd31014772520aa448f65ef991055d7f61582c65165f` |
| `schemars@1.2.1` | `a2b42f36aa1cd011945615b92222f6bf73c599a102a300334cd7f8dbeec726cc` |
| `serde_with@3.25.0` | `56cb1ca7c93ae63d6439b5250f6b6b040f7e121f32e5dd2f5d523dd4149b3204` |
| `spki@0.7.3` | `d91ed6c858b01f942cd56b37a94b3e0a1798290327d1236e4d9cf4eaca44d29d` |
| `tinystr@0.8.3` | `c8323304221c2a851516f22236c5722a72eaa19749016521d6dff0824447d96d` |
| `wasmtime-environ@48.0.11` | `f25844ee95522f697b1fa2c5ed6c4fd6962e35388de10c1267b29967a9b0f46e` |

## Decisão e próximos passos

- Atualizar P329: `phc` e `portable-atomic-util` são as origens metadata demonstradas para `base64ct/alloc` e `portable-atomic/require-cas`; `bytes`/`futures-core` não têm aresta de entrada ativa demonstrada.
- Atualizar P330: `schemars@0.9.0` e `@1.2.1` pedem `serde_json/alloc` em ramos ausentes do tree; `serde_with` e `tinystr` não são os caminhos da árvore inversa consultada. A origem de `time/serde-well-known` permanece aberta.
- Preservar `cargo tree` e metadata como observações com proveniências distintas. A investigação não escolhe qual interface representa exatamente as unidades compiladas ou o campo `resolved_features` do sidecar.

## Estado

Foram executadas apenas consultas de metadata/tree e leitura estática de manifests/checksums offline e locked. Nenhum build, teste, Nextest, runtime, código ou dependência foi alterado. Snapshot, ADR e arquitetura permanecem sem mudança. P35 e Gate A00 continuam pendentes.

## Rechecagem da feature de time — P332

P332 confirma que o nó metadata `serde_with@3.25.0` resolve `alloc,default,macros,std`, sem `time_0_3`; nenhum package pede `serde_with/time_0_3` e a única declaração de dependente que encaminha `serde-well-known` é a referência fraca em `serde_with/std`. Pela regra Cargo de `?/`, essa declaração não ativa sozinha a dependência opcional. A árvore inversa de `time@0.3.47` também não mostra `serde_with`. Portanto, a origem de `time/serde-well-known` segue sem proveniência demonstrada. [P332](A00-P332-CARGO-TIME-WEAK-FEATURE-SOURCE-RECHECK-2026-12-14.md).
