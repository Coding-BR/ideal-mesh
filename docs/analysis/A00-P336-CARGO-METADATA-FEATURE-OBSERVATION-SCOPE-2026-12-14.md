# A00 P336 — semântica de observação das features Cargo

Data: 14/12/2026. **Reconsulta estática de metadata/tree no pin Freenet; sem build, teste, Nextest ou runtime.**

## Objetivo, escopo e critério de aceite

- **Objetivo:** decidir se `resolve.nodes[].features` pode ser serializado como `resolved_features` do perfil Cargo selecionado em P292.
- **Escopo:** Freenet `v0.2.177`, perfil P292/Linux, Cargo 1.95.0, workspace `resolver = "2"`, documentação atual do Cargo e código existente do gerador SBOM.
- **Interfaces afetadas:** proposta de sidecar P325, observações de features de `cargo metadata` e `cargo tree`; nenhum formato CycloneDX, parser ou CLI foi implementado.
- **Risco principal:** uma lista agregada pode parecer específica ao perfil e ainda misturar raízes do workspace, dev-dependencies, host/target ou resolver diferente.
- **Critério:** reproduzir a comparação do pin, verificar a semântica documentada das duas interfaces e escolher nomes/fonte que não afirmem paridade com unidades compiladas sem evidência.

## Reconsulta do perfil P292/Linux

- **Pin:** Freenet `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`; `Cargo.toml` define `resolver = "2"`.
- **Cargo:** 1.95.0 (`f2d3ce0bd`, 2026-03-21), imagem `rust:1.95.0-bookworm`, digest `sha256:6258907abe69656e41cd992e0b705cdcfabcbbe3db374f92ed2d47121282d4a1`.
- **Isolamento:** Docker Desktop/WSL2, `--network none`, root filesystem read-only, checkout e registry read-only, `/tmp` tmpfs. Os dois artefatos foram gravados em diretório temporário fora do checkout.

Comandos repetidos, com a mesma seleção P292:

```text
cargo metadata --offline --locked --manifest-path Cargo.toml --format-version 1 --filter-platform x86_64-unknown-linux-gnu --no-default-features --features trace,websocket,redb,wasmtime-backend,testing,freenet/quic-panic-injection,freenet/test-network

cargo tree --offline --locked --quiet --manifest-path Cargo.toml --workspace --exclude freenet-ping-types --target x86_64-unknown-linux-gnu --no-default-features --features "trace,websocket,redb,wasmtime-backend,testing,freenet/quic-panic-injection,freenet/test-network" --edges normal,build,dev --prefix none --format "{p} {f}" --color never
```

| Medida | Reconsulta P336 |
|---|---:|
| `resolve.nodes` do metadata | 571 |
| Pacotes distintos `name@version` no tree | 534 |
| Metadata-only / tree-only | **37 / 0** |
| Pacotes comuns com features diferentes | **25** |
| Features extras no metadata, após unir ocorrências do tree por pacote | **45** |
| Features extras no tree | **0** |
| Linhas não vazias do tree | 1.726 |

Os hashes SHA-256 dos bytes brutos gravados são `metadata.json` `57ea98d1ca89000ba5b6ac0791623893a120161fe71315047c0a30132ca62ce5` e `tree-none.txt` `71cd514813bbcf3c67bbbf0b4347c02e66523e3734639fbf87c44ea810f39f67`.

Exemplos de features com assinatura de outra plataforma no metadata, mas ausentes da observação Linux do tree: `getrandom@0.2.17` (`js`, `js-sys`, `wasm-bindgen`), `getrandom@0.4.2` (`wasm_js`), `time@0.3.47` (`wasm-bindgen`) e `tokio@1.53.1` (`windows-sys`). P336 não atribui cada valor a uma aresta específica. P335 continua explicando apenas o conjunto de 37 nós metadata-only; essa filtragem não transforma a lista bruta de features em uma resolução exata do perfil.

## Contrato das interfaces Cargo

O [RFC 2957 de Cargo](https://rust-lang.github.io/rfcs/2957-cargo-features2.html#cargo-metadata) explicita que o campo `features` de `cargo metadata` continuaria usando o resolver original, mesmo quando o workspace opta pelo resolver v2. O RFC também enumera os dados de seleção que faltam no formato atual — seleção de packages do workspace, inclusão de dev-dependencies e relação host/target — e distingue `cargo tree`, que mostra features segundo o resolver novo. O pin P292 usa `resolver = "2"`; logo, as duas listas não têm contrato de paridade.

A [documentação atual de `cargo metadata`](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html) descreve saída para o workspace e informa que `--filter-platform` filtra o `resolve` pelo alvo, mas não oferece os controles `--workspace`, `--exclude` ou `--edges` usados por P292. A [issue #7754 do Cargo](https://github.com/rust-lang/cargo/issues/7754) permanece aberta com status `S-needs-design` e documenta a resolução de features no nível do workspace, inclusive quando uma seleção menor não usaria aqueles features. A discussão sobre omitir dev-dependencies foi redirecionada à [issue #14794](https://github.com/rust-lang/cargo/issues/14794), que ainda não fornece uma opção estável equivalente ao filtro de kinds do tree.

A documentação de [`cargo tree`](https://doc.rust-lang.org/cargo/reference/features.html#inspecting-resolved-features) recomenda `-e features` e `-f "{p} {f}"` para inspecionar as features habilitadas na árvore escolhida. Isso é uma observação mais fiel aos flags de seleção P292, mas continua sendo a árvore Cargo selecionada; não é, por si só, uma captura das unidades de compilação realmente usadas pelo Nextest.

## Decisão para o sidecar proposto

1. **Não definir `resolve.nodes[].features` como `resolved_features` exatas do perfil.** Preservá-las, se úteis, como observação bruta `cargo_metadata_features`, vinculada à versão, argumentos, alvo e escopo de workspace que as produziram.
2. Nomear a saída `cargo tree -f "{p} {f}"` como observação `cargo_tree_features`, agregada por Package ID e vinculada à seleção exata (roots, exclusões, alvo e edge kinds). Não omitir a ferramenta de origem nem generalizar esse valor como feature set de unidades compiladas.
3. Se o sidecar exigir features exatas de unidades do build/test, investigar um unit graph ou outra evidência emitida pela invocação efetiva antes de fixar o campo. O [unit graph do Cargo](https://doc.rust-lang.org/cargo/reference/unstable.html#unit-graph) continua instável/nightly nesta toolchain; a documentação diz que a consulta não compila unidades, mas P336 não a executou.
4. Manter `time/serde-well-known` (P332) e `rustc-demangle/std` (P333) como proveniência individual não atribuída. A limitação de contrato explica por que não se deve inferir a origem a partir da aresta metadata, mas não prova a causa de cada feature individual.

P336 fecha a questão de nomenclatura/escopo para não tratar metadata como fonte universal. Não fecha o contrato de unit graph de build/test, o sidecar v1, o parser Cargo-compatible, nem autoriza implementação antes do Gate A00.

## Estado

Somente `cargo metadata`/`cargo tree` offline e locked, leitura estática do manifest, do código do gerador e das interfaces Cargo. Nenhum build, teste, Nextest, benchmark, runtime, código ou dependência foi alterado. Nenhum snapshot ou ADR mudou. P35 e Gate A00 permanecem pendentes.


## Adendo P337 — evidência do unit graph

P337 executa duas vezes cargo test com unit graph no perfil de teste P292, em Cargo nightly, e as emissões coincidem byte a byte: 796 unidades, 534 packages e 16 packages com variantes de features por unidade. A união por package coincide com cargo tree. O flag não compila nada; o JSON representa o plano de unidades dessa invocação. A seleção não equivale ao Nextest do workflow, que usa filtros e uma etapa serial separada. O schema permanece instável/nightly e o resultado não afirma que unidades foram compiladas ou executadas. [Relatório P337](A00-P337-CARGO-TEST-UNIT-GRAPH-FEATURE-OBSERVATION-2026-12-14.md).
