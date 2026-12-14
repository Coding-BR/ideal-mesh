# A00 P330 — cadeia de features serde/time nos deltas Cargo

Data: 14/12/2026. **Leitura de manifests e consulta `cargo tree` no perfil diagnóstico amplo; sem build, teste, Nextest ou runtime.**

## Pergunta e escopo

P328 deixou como candidatos as referências fracas de `serde_with` para `serde_json/alloc` e `time/serde-well-known` ([P326](A00-P326-CARGO-TREE-RESOLVED-FEATURE-RECONCILIATION-2026-12-14.md), [P328](A00-P328-CARGO-OPTIONAL-FEATURE-DELTA-TRIAGE-2026-12-14.md)). P330 verifica quais deltas são consequências diretas de `time/serde-well-known` e quais ainda dependem de provar a origem dessa feature. Não reabre a comparação principal P292/Linux nem conclui que os campos metadata sejam unidades compiladas.

- **Pin:** Freenet `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`.
- **Toolchain:** Cargo 1.95.0 na imagem oficial `rust:1.95.0-bookworm`, digest `sha256:6258907abe69656e41cd992e0b705cdcfabcbbe3db374f92ed2d47121282d4a1`.
- **Perfil diagnóstico:** tree combinado `--target all`, sem exclusão; SHA-256 `99A6A4F7A0F7393F1FB7BEA95B7BE2A8522704E301131471F616879E01C752C4`. Metadata sem `--filter-platform`; SHA-256 `2884A146E22CC745034270BBCF8EB4239C2043B68027819020FFADD530067752` (P326).
- **Isolamento:** clone e cache Cargo somente para leitura, container sem rede e raiz read-only. A execução foi apenas `cargo tree --offline --locked`; os manifests vieram de archives cacheados verificados pelo checksum do lock.

## Features observadas no tree

| Pacote | Features em `cargo tree -f "{p} {f}"` | Delta metadata registrado em P326/P328 |
|---|---|---|
| `serde_with@3.25.0` | `alloc,default,macros,std`; não aparecem `json` nem `time_0_3`. | P328 confirma que o nó metadata contém `alloc,default,macros,std`; os pedidos extras estão nos pacotes opcionais referenciados. |
| `serde_json@1.0.154` | `default,raw_value,std`. | Metadata acrescenta `alloc`. |
| `time@0.3.47` | `alloc,formatting,macros,parsing,std,wasm-bindgen`. | Metadata acrescenta `serde` e `serde-well-known`. |
| `deranged@0.5.8` | `default,powerfmt`. | Metadata acrescenta `serde`. |
| `time-macros@0.2.27` | `formatting,parsing`. | Metadata acrescenta `serde`. |

## Cascata confirmada a partir de `time/serde-well-known`

No manifest travado de `time@0.3.47`, `serde-well-known` habilita `serde`, `formatting` e `parsing`. A feature `serde`, por sua vez, habilita `deranged/serde` e pede `time-macros?/serde`. A árvore já seleciona o macro opcional por `time/macros`; portanto, uma ativação de `time/serde` explica os extras `deranged/serde` e `time-macros/serde` no metadata.

Essa cadeia fecha a relação entre os dois deltas downstream e `time/serde`. Ela não prova quem ativa `time/serde-well-known` na seleção: a própria feature `time/serde-well-known` continua ausente do tree.

## Origem ainda candidata dos pedidos de raiz

Cargo documenta que `dep?/feature` não ativa uma dependência opcional e só solicita a feature se a dependência já tiver sido ativada no pacote. [Cargo features](https://doc.rust-lang.org/cargo/reference/features.html).

O manifest pinado de `serde_with@3.25.0` contém:

- `alloc` inclui a referência fraca `serde_json?/alloc`;
- `std` inclui `time_0_3?/serde-well-known` e `time_0_3?/std`;
- `json` habilita `dep:serde_json`, e `time_0_3` habilita `dep:time_0_3`.

No tree selecionado, `serde_with` tem `alloc,std`, mas não `json` nem `time_0_3`. `serde_json` e `time` aparecem no tree por outros ramos; `serde_json` também não tem `alloc`, e `time` não tem `serde`. Os weak references do manifest são, portanto, candidatos compatíveis com o delta, mas o pedido por si só não confirma que a dependência opcional correspondente esteja ativa dentro de `serde_with`. Manter abertos `serde_json/alloc` e a origem de `time/serde-well-known` até cruzar cada declaração com a aresta resolvida e o Package ID.

## Checksums dos archives

Os SHA-256 abaixo coincidem com Cargo.lock e com os `.crate` cacheados consultados:

| Pacote | SHA-256 |
|---|---|
| `serde_with@3.25.0` | `56cb1ca7c93ae63d6439b5250f6b6b040f7e121f32e5dd2f5d523dd4149b3204` |
| `serde_json@1.0.154` | `e7e9cc8b1b85264074fbcc02a88680c4096b1e47df8f739dceb03bf482f04bd6` |
| `time@0.3.47` | `743bd48c283afc0388f9b8827b976905fb217ad9e647fae3a379a9283c4def2c` |
| `deranged@0.5.8` | `7cd812cc2bc1d69d4764bd80df88b4317eaef9e773c75226407d9bc0876b211c` |
| `time-macros@0.2.27` | `2e70e4c5a0e0a8a4823ad65dfe1a6930e4f4d756dcd9dd7939022b5e8c501215` |

## Decisão e próximo passo

Registrar `time/serde-well-known → time/serde → deranged/serde,time-macros/serde` como uma cascata explicada pelos manifests pinados; manter a origem da feature de time e `serde_json/alloc` como hipóteses fracas. O sidecar deve preservar features do tree, features do metadata e proveniência por declaração em campos separados. Antes de implementar, completar o crosswalk por Package ID e estado da dependência opcional.

## Estado

Somente árvore Cargo offline/locked, manifests e checksums foram consultados. Nenhum build, teste, Nextest, runtime ou alteração de código ocorreu. Snapshot, ADR e arquitetura não mudaram; P35 e Gate A00 continuam pendentes.

## Adendo P331 — origem de serde_json e rechecagem do candidato time

O crosswalk por Package ID identificou `schemars@0.9.0` e `schemars@1.2.1` como nós metadata com arestas normais para `serde_json` que pedem `alloc`; ambos estão ausentes do tree `--target all`. A árvore inversa de `serde_json@1.0.154` mostra `tracing-subscriber` e `wasm-bindgen`, sem `schemars`, `tinystr` ou `serde_with`. A declaração `tinystr → serde_json/alloc` é apenas dev; a referência fraca de `serde_with` não constitui caminho na árvore consultada. Assim, `serde_json/alloc` é explicado por ramos metadata-only, não por uma aresta tree de `serde_with`.

Para `time@0.3.47`, a árvore inversa contém `cookie`, `tracing-appender` e `zip`, sem `serde_with`. P332 também verificou que o nó `serde_with` não resolve `time_0_3`, nenhum package pede esse feature e não há pedido direto por `time/serde-well-known`; a única declaração é fraca e não ativa a dependência sozinha. A origem metadata segue sem atribuição. A cascata downstream registrada acima não muda. [P331](A00-P331-CARGO-METADATA-EDGE-FEATURE-CROSSWALK-2026-12-14.md) · [P332](A00-P332-CARGO-TIME-WEAK-FEATURE-SOURCE-RECHECK-2026-12-14.md).
