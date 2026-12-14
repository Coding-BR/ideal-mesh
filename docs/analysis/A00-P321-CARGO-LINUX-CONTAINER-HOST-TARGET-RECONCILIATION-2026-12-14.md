# A00 P321 — reconciliação do grafo em container Linux host=alvo

Data: 14/12/2026. **Leitura estática de Cargo em container Linux isolado; não é aceitação do laboratório P35 nem evidência de build/teste.**

## Objetivo, escopo e limites

- **Objetivo:** repetir a seleção Freenet P292 com o host Cargo no mesmo triple Linux do alvo e medir as diferenças em relação ao tree Windows→Linux de P320.
- **Pin:** Freenet `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`; clone continuou limpo e foi montado somente para leitura.
- **Ambiente:** Docker Desktop Linux/amd64, imagem oficial `rust:1.95.0-bookworm`, digest `sha256:6258907abe69656e41cd992e0b705cdcfabcbbe3db374f92ed2d47121282d4a1`; kernel `6.18.33.2-microsoft-standard-WSL2`; host Rust `x86_64-unknown-linux-gnu`; Rust/Cargo 1.95.0.
- **Isolamento:** `--network none`, root filesystem read-only, clone e registry Cargo montados read-only, `/tmp` em tmpfs e saídas limitadas a uma pasta temporária. O container não executou builds, scripts, testes ou benchmark.
- **Limite:** o host de Cargo foi Linux e host=alvo, mas o kernel veio do WSL2 sob Windows. Isso reduz a diferença de plataforma do grafo; não prova que este seja um host físico/nativo aceito para P35.

## Seleção e proveniência

Dentro do container foram repetidos o `cargo tree` combinado e `cargo metadata` com os mesmos flags P292 documentados em P320: `--workspace --exclude freenet-ping-types --target x86_64-unknown-linux-gnu --no-default-features`, features `trace,websocket,redb,wasmtime-backend,testing,freenet/quic-panic-injection,freenet/test-network`, e kinds `normal,build,dev`. Os binários do toolchain fixado foram chamados diretamente dentro da imagem; o clone e a cache não foram alterados.

Os dois JSON de metadata — `--filter-platform host-tuple` e `--filter-platform x86_64-unknown-linux-gnu` — têm SHA-256 idêntico: `F8E962C06644423327DB0019AB651DE78BF0C311B85C5187C10EF93D946706CD`. O tree combinado tem SHA-256 `99BE57AD5B1FFEFE0422209AA6BFC0D33F1490D34CEC4D897D3C2E6494513AED`.

## Resultado host=alvo Linux

| Medida | Resultado |
|---|---:|
| Packages/nós em cada metadata filtrado | 571 |
| Roots após `--exclude freenet-ping-types` | 18 |
| Nós da árvore `name@version` | 534 |
| Pares source→dependency | 1.671 |
| Pares source→dependency→kind | 1.686 |
| Arestas normais / build / dev | 1.607 / 38 / 41 |
| Pares com vários kinds na árvore | 14 |
| Nós ambíguos ou ausentes no metadata | **0** |
| Arestas tipadas ausentes no metadata | **0** |

Entre os pares+kind selecionados, **16** mantêm mais de uma expressão `target`; **31** pares source→dependency têm declarações metadata distintas. Avaliar qual predicate está ativo ainda é necessário para emitir um sidecar `target` preciso. Essa ambiguidade não impediu o cruzamento do kind; nenhum dos 1.686 pares tipados ficou sem correspondência.

## Comparação direta com a execução Windows→Linux

| Medida | Windows→Linux (P320) | Container Linux host=alvo |
|---|---:|---:|
| Nós da árvore | 537 | 534 |
| Pares source→dependency | 1.675 | 1.671 |
| Pares source→dependency→kind | 1.690 | 1.686 |
| Nós só nesta árvore | 3 no Windows | 0 no Linux |
| Arestas tipadas só nesta árvore | 6 no Windows | 2 no Linux |
| Arestas tipadas comuns | — | 1.684 |

Os seis pares+kind exclusivos do tree Windows incluem `freenet → winres` (`build`), `chrono → windows-link`, `winres → toml`, `toml → serde`, `jobserver → getrandom` e `libssh2-sys → vcpkg` (`build`). Os dois exclusivos do tree Linux são `cc → libc` e `jobserver → libc` (`normal`). Os três nós ausentes no Linux são `winres`, `toml` e `windows-link`; não houve nó exclusivo Linux. Os 534 nós comuns mantêm o mesmo conjunto de features no formato `cargo tree`.

P320 também relatou 6/70/1.614 ao classificar as arestas do tree Windows pela presença nos dois mapas metadata. Essa classificação host-only/target-only/ambos não é a diferença entre as duas árvores: a execução Windows já tinha `--target` Linux e, por isso, continha dependências Linux do alvo; em contrapartida, ela não tinha as duas arestas de build do host Linux que P321 encontrou.

## Decisão e próximos passos

A consulta em container confirma que host=alvo Linux remove os três nós e seis arestas condicionados ao host Windows, acrescenta duas arestas de build Linux e preserva as features dos nós comuns. Assim, P320 não deve ser descrito como um catálogo puro do alvo: no host Windows, a árvore reuniu dependências do host e do alvo. A coleta P35 continua pendente porque o Docker Desktop desta máquina usa kernel WSL2 e o host não foi aceito para o laboratório.

Próximo passo documental: resolver as 16 famílias selecionadas com vários predicates `target` usando os cfgs do triple Linux, mantendo a comparação de Cargo como evidência de grafo e não como prova das unidades Nextest. Antes de P35, ainda é necessário host Linux/VM formalmente aceito, recibo do ambiente e os demais critérios da matriz.

## Estado

Sem mudança no candidato, no snapshot, no ADR ou na arquitetura. Cargo metadata/tree foram somente leitura, offline e locked; nenhum build ou teste foi executado. [P320 — cruzamento Windows/metadata](A00-P320-CARGO-TREE-METADATA-EDGE-KIND-RECONCILIATION-2026-12-14.md) · [P35 — matriz de laboratório](A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md).

## Adendo P322 — predicates target no perfil Linux

P322 avaliou contra `rustc --print cfg` do Linux x86_64 GNU todas as declarações target dos 1.686 pares+kind do tree. Nenhum ficou sem predicate ativo. Dos 16 grupos múltiplos, 14 têm uma declaração ativa; dois pares `freenet-stdlib → serde_with` têm as declarações `*` e `cfg(any(unix, windows))` ativas. O sidecar precisa manter essa sobreposição ou normalizá-la por regra explícita. A conclusão é só para P292/Linux, sem rustflags nem cfg custom; P35 permanece pendente. [P322](A00-P322-CARGO-TARGET-CFG-PREDICATE-RESOLUTION-2026-12-14.md).
