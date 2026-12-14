# A00 P326 — reconciliação de features resolvidas com Cargo tree

Data: 14/12/2026. **Consulta de grafo Cargo no Freenet fixado; não é evidência de build, teste, Nextest ou aceite P35.**

## Pergunta e limites

P325 deixou em aberto a origem de `resolved_features` no sidecar. P326 compara a saída documentada de `cargo tree -f "{p} {f}"` — lista de features habilitadas por pacote — com `resolve.nodes[].features` de `cargo metadata` para a seleção Freenet P292. A comparação serve para escolher uma fonte de dados; não declara que nenhuma das interfaces corresponda ao conjunto exato de unidades compiladas pelo Nextest.

## Proveniência da consulta

- **Pin:** Freenet `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`.
- **Cargo:** 1.95.0 (`f2d3ce0bd`, 2026-03-21), em imagem `rust:1.95.0-bookworm`, digest `sha256:6258907abe69656e41cd992e0b705cdcfabcbbe3db374f92ed2d47121282d4a1`.
- **Host/alvo principal:** `x86_64-unknown-linux-gnu` em Docker Desktop/WSL2. O clone e as caches Cargo foram somente leitura; container sem rede, raiz somente leitura e `/tmp` em tmpfs.
- **Seleção P292:** `--workspace --exclude freenet-ping-types --target x86_64-unknown-linux-gnu --edges normal,build,dev --no-default-features --features trace,websocket,redb,wasmtime-backend,testing,freenet/quic-panic-injection,freenet/test-network`.
- **Comando de árvore:** `cargo tree --offline --locked --manifest-path Cargo.toml` mais a seleção acima e `--prefix depth --format "{p} {f}"`.
- **Metadata P321:** `cargo metadata --offline --locked --manifest-path Cargo.toml --format-version 1 --filter-platform x86_64-unknown-linux-gnu` com as mesmas flags de feature; SHA-256 `F8E962C06644423327DB0019AB651DE78BF0C311B85C5187C10EF93D946706CD`.

Cargo documenta `{f}` como as features habilitadas no pacote. [Cargo tree](https://doc.rust-lang.org/cargo/commands/cargo-tree.html). O `resolve` de metadata inclui as dependências resolvidas do workspace; `--filter-platform` filtra esse output para a plataforma indicada. [Cargo metadata](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html).

## Resultado da seleção P292/Linux

O tree deduplicado tem SHA-256 `E101B7731BD30F83F4B50817CC150F2FCC185DE7542602B5293F57D13A8729BE`, 1.726 linhas não vazias e 534 chaves `name@version`; o parser não teve falhas. Dezesseis pacotes aparecem com mais de uma lista de features entre ocorrências. Unir as listas por chave não altera a conclusão:

| Comparação com `metadata` Linux P321 | Resultado |
|---|---:|
| Chaves da árvore com correspondência | 534/534 |
| Pacotes com diferença de features | **25** |
| Somente features da árvore | 0 |
| Somente features do metadata | **25** |
| Diferenças nos dois sentidos | 0 |
| Nós metadata sem chave na árvore | 37 |

Exemplos de features adicionais no metadata são `getrandom@0.2.17` (`js`, `js-sys`, `wasm-bindgen`), `sysinfo@0.37.2` (`objc2-core-foundation`, `windows`), `tokio@1.53.1` (`windows-sys`), `time@0.3.47` (`serde`, `serde-well-known`, `wasm-bindgen`) e `serde_json@1.0.154` (`alloc`). Ao todo, os 25 pacotes divergentes são: `base64ct`, `bitflags`, `deranged`, `derive_more`, `derive_more-impl`, `foldhash`, `futures-io`, `getrandom` (0.2.17 e 0.4.2), `miniz_oxide`, `nix`, `portable-atomic`, `ring`, `rustc-demangle`, `rustls-pki-types`, `serde_json`, `sha2`, `simd-adler32`, `stable_deref_trait`, `syn`, `sysinfo`, `time`, `time-macros`, `tinyvec` e `tokio`.

### Controles de escopo

- Com `--no-dedupe`, o arquivo cresce para 224.345 linhas (SHA-256 `2E48ACD2F04C9A9538003834C0EF8EF1C728C4FF0E45F460D6AE410DE7B843D9`), mas mantém 534 chaves, 16 pacotes com listas distintas por ocorrência e as mesmas 25 diferenças. A deduplicação não explica a divergência.
- Remover `--exclude freenet-ping-types` acrescenta esse membro como raiz impressa; ele já aparecia como dependência transitiva. O conjunto continua em 534 chaves e o cruzamento continua com 25 diferenças. A exclusão, isoladamente, não explica o resultado observado.
- Como diagnóstico separado, uma árvore sem exclusão com `--target all` teve 767 chaves. Metadata sem `--filter-platform` teve 824 nós/chaves únicos; nas 767 chaves comuns, restaram 10 diferenças, todas com features adicionais no metadata, e 57 chaves do metadata não apareceram na árvore. O arquivo da árvore `--target all` tem SHA-256 `99A6A4F7A0F7393F1FB7BEA95B7BE2A8522704E301131471F616879E01C752C4`; o metadata sem filtro tem SHA-256 `2884A146E22CC745034270BBCF8EB4239C2043B68027819020FFADD530067752`. Esse experimento muda deliberadamente o escopo de plataforma e não substitui a comparação P292/Linux.

## Decisão documental

`cargo tree -f "{p} {f}"` fornece features habilitadas visíveis na árvore selecionada e é uma fonte candidata útil. Porém, neste pin, sua união por pacote não coincide com `resolve.nodes[].features` do metadata, mesmo após controlar deduplicação e exclusão; ampliar a árvore para todas as plataformas reduz, mas não zera, as diferenças. O motivo completo das diferenças ainda não foi isolado. Portanto, o sidecar não deve chamar qualquer uma dessas listas de `resolved_features` exatas sem fixar e validar a semântica de seleção que o campo pretende representar.

Próximo passo: rastrear as diferenças restantes em pacotes representativos e estabelecer qual conjunto descreve a seleção workspace/P292 para o propósito do atlas. Até lá, registrar features solicitadas na CLI separadamente de features observadas por ferramenta e não usar a igualdade com metadata como critério cego. Gate A00 não permite implementar a extensão ainda.

## Escopo e estado

Foram executadas apenas consultas `cargo tree` e `cargo metadata` offline/locked; nenhum binário, script do candidato, build, teste, benchmark, Nextest ou runtime foi iniciado. O candidato, snapshots, ADRs, dependências e arquitetura não mudaram. Container WSL2 não foi aceito como laboratório Linux P35; P35 e Gate A00 seguem pendentes.

## Adendo P327 — ramo opcional `borsh`

P327 rastreou `syn/fold`, um dos dez deltas que persistiram na comparação `--target all`: metadata mantém `bit-vec → borsh → borsh-derive → syn`, embora `bit-vec` tenha apenas `default,std` e declare `borsh` opcional. O tree P292 e o controle de todos os membros sem deduplicação não incluem esse ramo. Isso explica um caso específico; os demais deltas permanecem sem atribuição. [P327](A00-P327-CARGO-METADATA-OPTIONAL-EDGE-FEATURE-DELTA-2026-12-14.md).

## Adendo P335 — conjunto de nós após filtrar optionals inativos

P335 reproduziu o conjunto de pacotes após comparar as features de cada node com os manifests: 55 registros de `dep_kinds` opcionais sem ativador foram removidos, e a caminhada dos 18 roots produziu 534 nós, exatamente o `cargo tree` P292/Linux. Assim, a diferença de 37 nós metadata-only foi explicada por arestas opcionais que a saída metadata ainda lista; as 25 diferenças de feature list nos nodes comuns continuam pendentes e não são cobertas por esse resultado. [P335](A00-P335-CARGO-METADATA-INACTIVE-OPTIONAL-EDGE-RECONCILIATION-2026-12-14.md).

## Adendo P336 — limite de semântica do metadata

P336 reproduziu os 25 pacotes divergentes e contou 45 nomes de feature a mais no metadata, todos sem correspondente no tree Linux. A diferença não deve ser resolvida por uma atribuição causal única por edge: o RFC 2957 documenta que `resolve.nodes[].features` preserva o resolver original, mesmo em workspace `resolver = "2"`, enquanto `cargo tree` expõe a seleção atual. O campo do metadata deixa de ser candidato a `resolved_features` universal; guardar observações específicas por ferramenta/escopo. A causa individual de `time/serde-well-known` e `rustc-demangle/std` permanece aberta. [P336](A00-P336-CARGO-METADATA-FEATURE-OBSERVATION-SCOPE-2026-12-14.md).
