# A00 P328 — triagem de features por dependências opcionais

Data: 14/12/2026. **Leitura de manifests e resolução Cargo nos pins; sem build, teste, Nextest ou runtime.**

## Objetivo e base

P326 encontrou dez chaves `name@version` com features adicionais no metadata mesmo ao comparar o inventário `--target all`; P327 explicou `syn/fold` por um ramo opcional `bit-vec → borsh → borsh-derive`. P328 verifica outros casos no mesmo pin, comparando manifests de crate fixados em `Cargo.lock`, os nós do metadata sem `--filter-platform` e a árvore combinada Cargo 1.95.0.

- **Pin:** Freenet `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`.
- **Metadata sem filtro:** SHA-256 `2884A146E22CC745034270BBCF8EB4239C2043B68027819020FFADD530067752`.
- **Tree `--target all`:** SHA-256 `99A6A4F7A0F7393F1FB7BEA95B7BE2A8522704E301131471F616879E01C752C4`.
- **Ambiente:** imagem Linux P321/P326, Cargo 1.95.0, cache/clone somente leitura, container sem rede. Os archives consultados batem com seus checksums em Cargo.lock.

O Cargo Book documenta que dependências opcionais ficam desativadas até serem habilitadas por uma feature; uma referência fraca `dep?/feature` só pede a feature da dependência opcional se ela também for ativada. [Cargo features](https://doc.rust-lang.org/cargo/reference/features.html). O formato `cargo tree -f "{p} {f}"` lista as features habilitadas que a árvore selecionada mostra. [Cargo tree](https://doc.rust-lang.org/cargo/commands/cargo-tree.html).

## Dois casos diretos de declarações opcionais

| Delta metadata→tree | Manifest e estado do pacote fonte | Resultado observado |
|---|---|---|
| `ring@0.17.14/std` | `hickory-proto@0.26.4` tem `ring` opcional com `features=["std"]`; a feature que habilita a dependência é `dnssec-ring`. O nó selecionado `hickory-proto` tem `access-control,std`, sem `dnssec-ring`. Archive SHA-256 `927C672DC4FD1E4B7CFCB7B751FE1D5766638080B8D243B78165EF660C2061E7`. | Metadata inclui `std` em `ring`; a árvore inclui `ring` por outras dependências, mas não mostra `std`. A declaração opcional de `hickory-proto` explica esse feature extra no metadata. |
| `tinyvec@1.11.0/grab_spare_slice` | `bs58@0.5.1` tem dependência `tinyvec` opcional com `features=["grab_spare_slice"]` e `default-features=false`. Seu nó P292 tem `alloc,default,std`, sem a feature implícita `tinyvec`. Archive SHA-256 `BF88BA1141D185C399BEE5288D850D63B8369520C1EAFC32A0430B5B6C287BF4`. | Metadata inclui `grab_spare_slice` em `tinyvec`; a árvore inclui `tinyvec` via outras dependências, mas não essa feature. O pedido pertence ao ramo opcional de `bs58` não selecionado. |

Essas declarações atribuem dois features extras a ramos opcionais ausentes da árvore selecionada, além do caso `syn/fold` documentado em P327. Isso não afirma que todos os deltas metadata sejam causados pelo mesmo mecanismo.

## Caminhos fracos que ainda precisam de confirmação

`serde_with@3.25.0` aparece com `alloc,default,macros,std`, sem `json` ou `time_0_3`. Seu manifest contém referências fracas `serde_json?/alloc` e `time_0_3?/serde-well-known`; o metadata acrescenta `serde_json/alloc` e `time/serde-well-known`, enquanto o tree não. O archive SHA-256 é `56CB1CA7C93AE63D6439B5250F6B6B040F7E121F32E5DD2F5D523DD4149B3204`.

Esse é um caminho de proveniência compatível com os valores observados, mas não fecha a semântica de ativação quando essas dependências também aparecem por outros pacotes na resolução workspace. Os extras `time/serde`, `deranged/serde` e `time-macros/serde` são consistentes com a feature `serde-well-known` de `time`, sem provar a origem inicial. P326/P327/P328 deixam sem atribuição completa `base64ct/alloc`, `portable-atomic/require-cas` e `rustc-demangle/std`, além desses caminhos fracos.

## Decisão e próximo passo

O metadata pode carregar pedidos de features de declarações opcionais que não aparecem na árvore da seleção; por isso, `resolve.nodes[].features` não deve ser copiado como se fosse o conjunto de features do tree P292. Para o sidecar, guardar a saída da árvore como observação da seleção e os dados do metadata como catálogo/crosswalk; manter o nome `resolved_features` provisório até fixar a semântica desejada e explicar os deltas restantes. `cargo tree` continua sendo uma visão do grafo, não recibo das unidades efetivamente compiladas por Nextest.

## Estado

Somente manifests cacheados com checksum de Cargo.lock, JSON metadata e saídas `cargo tree` foram lidos. Nenhum build, teste, Nextest, candidato, snapshot, ADR ou dependência foi alterado/executado. P35 e Gate A00 seguem pendentes.
