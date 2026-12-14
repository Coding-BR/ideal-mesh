# A00 P329 — triagem de três deltas ainda sem atribuição

Data: 14/12/2026. **Consultas Cargo e leitura de manifests no pin Freenet; sem build, teste, Nextest ou runtime.**

## Objetivo e base

P326 reduziu para dez os pacotes com features adicionais no metadata ao comparar o perfil diagnóstico `--target all`; P327 explicou `syn/fold`, e P328 explicou `ring/std` e `tinyvec/grab_spare_slice`. P329 rastreia três diferenças que ainda não tinham atribuição completa, sem generalizar um caminho aos demais deltas.

- **Pin:** Freenet `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`.
- **Toolchain:** Cargo 1.95.0, imagem `rust:1.95.0-bookworm`, digest `sha256:6258907abe69656e41cd992e0b705cdcfabcbbe3db374f92ed2d47121282d4a1`.
- **Comparação ampla P326:** metadata sem filtro, SHA-256 `2884A146E22CC745034270BBCF8EB4239C2043B68027819020FFADD530067752`; tree `--target all`, SHA-256 `99A6A4F7A0F7393F1FB7BEA95B7BE2A8522704E301131471F616879E01C752C4`.
- **Consulta P329:** clone do pin e cache Cargo montados somente para leitura, container sem rede e raiz read-only; `cargo metadata --offline --locked` e `cargo tree --offline --locked` no escopo amplo. Os archives consultados tiveram SHA-256 idêntico ao checksum correspondente do Cargo.lock.

Cargo documenta que dependências opcionais só entram no grafo quando ativadas, e que `dep?/feature` habilita uma feature da dependência opcional apenas se aquela dependência já foi ativada. [Cargo features](https://doc.rust-lang.org/cargo/reference/features.html). A saída de `cargo tree -f "{p} {f}"` e `resolve.nodes[].features` continuam sendo observações distintas neste pin; P326 registra os hashes e a contagem comparada.

## Proveniência encontrada

| Delta metadata→tree | Observação no grafo selecionado | Declaração do manifest pinado | Estado |
|---|---|---|---|
| `base64ct@1.8.3/alloc` | Metadata registra `base64ct` com `alloc`; o tree amplo chega a `base64ct` por `argon2`, sem o caminho `phc` ou `spki`. Os nós metadata `phc@0.6.1` (`alloc`) e `spki@0.7.3` (`alloc,std`) não aparecem como linhas na árvore ampla. | `phc` declara `alloc = ["base64ct/alloc"]`; `spki` declara `alloc = ["base64ct?/alloc", "der/alloc"]` e tem `base64ct` opcional. | Os manifests identificam uma origem direta em `phc` e uma relação fraca em `spki`; a ativação dessas arestas no conjunto agregado do metadata permanece candidata. |
| `portable-atomic@1.13.1/require-cas` | Metadata registra `default,fallback,require-cas`; o tree registra `default,fallback`. A árvore ativa `portable-atomic` no ramo de `once_cell`, enquanto os nós selecionados `bytes` (`default,serde,std`) e `futures-core` (`alloc,default,std`) não mostram os nomes das dependências opcionais. | `bytes` renomeia uma dependência opcional para `extra-platforms`, package `portable-atomic`, com `features=["require-cas"]`; `futures-core` declara `portable-atomic` opcional com a mesma feature. | Os dois manifests oferecem fontes concretas para o pedido extra e suas dependências opcionais não aparecem ativadas nos features do tree. A atribuição exata do pedido agregado a cada aresta ainda é candidata. |
| `rustc-demangle@0.1.27/std` | Metadata registra `std`; o tree deixa esse pacote sem features listadas. A árvore mostra `rustc-demangle` sob `backtrace` e `wasmtime-environ` com `std`, sem `demangle`. | `wasmtime-environ` define `std` incluindo `rustc-demangle?/std`; sua feature `demangle` habilita `dep:rustc-demangle`, declarado opcional. `backtrace` é outra aresta que coloca `rustc-demangle` no tree. | A combinação corresponde a um caminho fraco para dependência opcional já presente por outro pacote; é uma hipótese forte, ainda sem confirmação por aresta resolvida. |

## Checagem dos archives

Cada SHA abaixo é igual ao checksum do pacote em `Cargo.lock` e ao SHA-256 do `.crate` cacheado que forneceu o manifest lido:

| Pacote | SHA-256 |
|---|---|
| `argon2@0.6.0` | `134c52ddac6d63c576bef8168db10c83c49c26444ecbc68060fef078925a901c` |
| `phc@0.6.1` | `44dc769b75f93afdddd8c7fa12d685292ddeff1e66f7f0f3a234cf1818afe892` |
| `spki@0.7.3` | `d91ed6c858b01f942cd56b37a94b3e0a1798290327d1236e4d9cf4eaca44d29d` |
| `base64ct@1.8.3` | `2af50177e190e07a26ab74f8b1efbfe2ef87da2116221318cb1c2e82baf7de06` |
| `bytes@1.12.2` | `776dfebd015e2d8732c684a2c71003674ccb49457b539b9e82151ba38e96dd7c` |
| `futures-core@0.3.34` | `92d699e522242e69e3003b94ecc1f960f3a5e015aa7c5d7486e65ad01dd94f5e` |
| `once_cell@1.21.4` | `9f7c3e4beb33f85d45ae3e3a1792185706c8e16d043238c593331cc7cd313b50` |
| `portable-atomic@1.13.1` | `c33a9471896f1c69cecef8d20cbe2f7accd12527ce60845ff44c153bb2a21b49` |
| `wasmtime-environ@48.0.11` | `f25844ee95522f697b1fa2c5ed6c4fd6962e35388de10c1267b29967a9b0f46e` |
| `backtrace@0.3.76` | `bb531853791a215d7c62a30daf0dde835f381ab5de4589cfe7c649d2cbe92bd6` |
| `rustc-demangle@0.1.27` | `b50b8869d9fc858ce7266cce0194bd74df58b9d0e3f6df3a9fc8eb470d95c09d` |

## Decisão e próximo passo

P329 localiza declarações relacionadas aos três valores metadata-only, mas não converte isso em prova de quais unidades Cargo compilariam nem em definição universal de `resolved_features`. `deranged/serde`, `serde_json/alloc`, `time/serde` e `time-macros/serde` ainda não têm proveniência fechada; os caminhos `serde_with` para JSON e time continuam candidatos de P328. O sidecar deve manter features do tree selecionado, features do metadata e declarações/arestas como campos de proveniência separados. Antes de implementar o sidecar, fechar o crosswalk por Package ID, dependência opcional, feature e alvo na seleção exata; preservar as hipóteses como hipóteses.

## Estado

Foram lidos manifests e checksums dos archives cacheados e executadas apenas consultas Cargo offline/locked no container read-only. Nenhum build, teste, Nextest ou runtime ocorreu; não houve alteração de código, dependências, snapshot, ADR ou arquitetura. P35 e Gate A00 continuam pendentes.

## Adendo P331 — proveniência por Package ID e aresta

O crosswalk P331 refinou as atribuições. `phc@0.6.1` tem nó metadata `alloc` e feature direta `base64ct/alloc`; `spki@0.7.3` fornece uma segunda referência fraca no mesmo ramo metadata-only. Para `portable-atomic/require-cas`, a aresta metadata demonstrada vem de `portable-atomic-util@0.2.7` (`alloc`, dependência não opcional); as declarações opcionais de `bytes` e `futures-core` não aparecem como arestas de entrada correspondentes no crosswalk. Portanto, a tabela P329 que as listava como fontes possíveis foi refinada: não são causas ativas demonstradas.

Para `rustc-demangle/std`, metadata lista a aresta opcional de `wasmtime-environ` com `std`, enquanto o tree seleciona o crate por `backtrace` sem features e deixa `wasmtime-environ` sem `demangle`. A referência fraca continua candidata, não causa fechada. P331 também cruza `serde_json/alloc` e `time/serde-well-known`; veja [P331](A00-P331-CARGO-METADATA-EDGE-FEATURE-CROSSWALK-2026-12-14.md). A origem global de `resolved_features` permanece em aberto.

## Adendo P333 — rechecagem do caminho fraco de rustc-demangle

P333 consultou a árvore inversa do pin `--target all`: `rustc-demangle@0.1.27` aparece somente por `backtrace@0.3.76`, sem features, e `wasmtime-environ` não aparece no caminho. O manifest confirma que `demangle` habilita `dep:rustc-demangle`, mas o nó metadata ativo tem `std` sem `demangle`; `std` contém apenas `rustc-demangle?/std`. Portanto, a referência fraca não é uma origem tree ativa demonstrada. Metadata ainda lista `rustc-demangle/std`, cuja proveniência segue aberta. [P333](A00-P333-CARGO-RUSTC-DEMANGLE-WEAK-FEATURE-RECHECK-2026-12-14.md).
