# A00 P334 — crosswalk de nós entre Cargo metadata e tree

Data: 14/12/2026. **Reconsulta offline/locked do grafo Freenet; sem build, teste, Nextest ou runtime.**

## Pergunta e limite

P326/P321 registraram 571 nós em `cargo metadata --filter-platform x86_64-unknown-linux-gnu` e 534 chaves `name@version` em `cargo tree` para a seleção P292/Linux. P332 pediu alinhar o escopo de seleção antes de atribuir features extras a arestas que o tree não mostra. P334 confirma a contagem com chaves de Package ID e identifica as arestas que entram nos nós metadata-only; não fecha a causa da divergência.

## Base reproduzida

- **Pin:** Freenet `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`.
- **Cargo:** `1.95.0`, imagem `rust:1.95.0-bookworm`, digest `sha256:6258907abe69656e41cd992e0b705cdcfabcbbe3db374f92ed2d47121282d4a1`.
- **Alvo:** `x86_64-unknown-linux-gnu`; host Linux dentro do container Docker Desktop/WSL2 P321.
- **Features:** `trace,websocket,redb,wasmtime-backend,testing,freenet/quic-panic-injection,freenet/test-network`; `--no-default-features`.
- **Metadata:** `cargo metadata --offline --locked --quiet --manifest-path Cargo.toml --format-version 1 --filter-platform x86_64-unknown-linux-gnu --no-default-features --features <features>`.
- **Tree:** `cargo tree --offline --locked --manifest-path Cargo.toml --workspace --exclude freenet-ping-types --target x86_64-unknown-linux-gnu --no-default-features --features <features> --edges normal,build,dev --prefix none --format '{p} {f}' --color never`.
- Checkout e cache foram somente leitura; container sem rede e filesystem raiz somente leitura.

`--prefix none` só removeu os prefixos visuais para permitir comparar as linhas; o conjunto de nós foi deduplicado por `name@version`. IDs de metadata foram associados aos nomes/versões pelo campo `packages[].id`.

## Resultado

| Medida | Metadata | Tree |
|---|---:|---:|
| `packages` / `resolve.nodes` / chaves deduplicadas | 571 / 571 / 571 | — |
| Membros padrão do workspace / roots exibidos | 19 / — | 18 |
| Chaves distintas `name@version` | 571 | 534 |
| Só metadata | **37** | 0 |
| Só tree | 0 | 0 |

Os 37 nós exclusivos do metadata e seus pais diretos no `resolve` são:

| Nó exclusivo no metadata | Pai(s) direto(s) no `resolve` |
|---|---|
| `addr2line@0.26.1` | `wasmtime@48.0.11` |
| `base64@0.23.1` | `serde_with@3.25.0` |
| `borsh-derive@1.8.1` | `borsh@1.8.1` |
| `borsh@1.8.1` | `bit-vec@0.10.2` |
| `const-oid@0.9.6` | `der@0.7.10` |
| `cpp_demangle@0.5.1` | `wasmtime-environ@48.0.11` |
| `defmt-macros@1.1.1` | `defmt@1.1.1` |
| `defmt-parser@1.0.0` | `defmt-macros@1.1.1` |
| `defmt@1.1.1` | `jiff-core@0.1.0`, `jiff@0.2.35` |
| `der@0.7.10` | `pkcs8@0.10.2`, `spki@0.7.3` |
| `dyn-clone@1.0.20` | `schemars@0.9.0`, `schemars@1.2.1` |
| `embedded-io@0.4.0`, `embedded-io@0.6.1` | `postcard@1.1.3` |
| `glam@0.30.10`, `glam@0.31.1`, `glam@0.32.1`, `glam@0.33.2` | `nalgebra@0.35.0` |
| `hashbrown@0.12.3` | `indexmap@1.9.3` |
| `indexmap@1.9.3` | `serde_with@3.25.0` |
| `jiff-core@0.1.0` | `jiff@0.2.35` |
| `jiff-core@1.0.2` | `jiff@1.0.3` |
| `jiff@0.2.35`, `jiff@1.0.3` | `serde_with@3.25.0` |
| `num-bigint@0.4.6` | `num-rational@0.4.2` |
| `password-hash@0.6.1` | `argon2@0.6.0` |
| `phc@0.6.1` | `password-hash@0.6.1` |
| `pkcs8@0.10.2` | `ed25519@2.2.3` |
| `quinn-proto@0.11.19` | `quinn@0.11.12` |
| `quinn@0.11.12` | `reqwest@0.12.28` (`cfg(not(target_arch = "wasm32"))`) |
| `ref-cast-impl@1.0.25` | `ref-cast@1.0.25` |
| `ref-cast@1.0.25` | `schemars@0.9.0`, `schemars@1.2.1` |
| `schemars@0.9.0`, `schemars@1.2.1` | `serde_with@3.25.0` |
| `spki@0.7.3` | `pkcs8@0.10.2` |
| `wasmparser@0.263.0` | `wasm-encoder@0.263.0` |
| `wasmtime-internal-fiber@48.0.11` | `wasmtime@48.0.11` |
| `wasmtime-internal-jit-debug@48.0.11` | `wasmtime@48.0.11` |

As 41 entradas de aresta que chegam a esses nós têm `kind=normal`; 40 têm `target=null` e uma tem o predicate Linux ativo `cfg(not(target_arch = "wasm32"))`. Portanto, a diferença de 37 nós não é explicada simplesmente por arestas `build`/`dev` ou por um target incompatível. P331/P332 já mostram, por exemplo, que metadata conserva dependências de `schemars` sob `serde_with` embora as features do nó `serde_with` não mostrem `schemars_0_9`, `schemars_1` nem `time_0_3`; a causalidade permanece sem demonstração.

## Escopo dos comandos e conclusão

O metadata JSON cobre o workspace e informa 19 membros padrão. `cargo metadata --help` não expõe seletores `--workspace` ou `--exclude`; o `cargo tree` deste perfil seleciona 18 roots depois de excluir `freenet-ping-types`. A árvore P326 sem essa exclusão continuou com 534 chaves, então a exclusão, isoladamente, não explica os 37 nós.

Cargo documenta que o metadata resolve o grafo do workspace, que `--filter-platform` filtra a saída `resolve` e que as definições de pacote mantêm suas declarações; o tree oferece seleção de workspace, exclusões e filtro de target. [Cargo metadata](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html) · [Cargo tree](https://doc.rust-lang.org/cargo/commands/cargo-tree.html). Embora as interfaces tenham seletores diferentes, os dados disponíveis ainda não explicam por que esses 37 nós aparecem como arestas normais resolvidas no metadata e não na árvore com o perfil correspondente. P334 não atribui a diferença a bug do Cargo e não escolhe uma das saídas como `resolved_features` universal. A fonte do sidecar continua pendente.

## Estado

Somente `cargo metadata`, `cargo tree` e inspeção de saída no pin P321, todos offline/locked; nenhuma compilação, execução de script do candidato, teste, Nextest, benchmark ou runtime. Sem alteração de código, dependências, arquitetura, snapshots ou ADRs. P35 e Gate A00 permanecem pendentes.

## Atualização P335

P335 filtrou as arestas opcionais sem feature ativa e reproduziu exatamente os 534 nós do tree. A conclusão provisória desta nota de que a causa permanecia aberta foi substituída por esse resultado para o conjunto de pacotes. Os deltas de features em nodes compartilhados continuam em análise. [P335](A00-P335-CARGO-METADATA-INACTIVE-OPTIONAL-EDGE-RECONCILIATION-2026-12-14.md).
