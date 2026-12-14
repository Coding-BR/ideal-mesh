# A00 P314 — perfis dev e limite do gerador SBOM para P35

Data: 14/12/2026. **Leitura estática de manifests, workflows e ferramenta local; nenhum comando Cargo foi executado contra candidatos.**

## Objetivo, escopo, riscos e aceite

- **Objetivo:** transformar a lacuna P313 em perfis concretos de dependências de teste e verificar se o gerador SBOM versionado consegue representá-los.
- **Escopo:** pins FIPS `v0.5.3`, Freenet `v0.2.177` e rust-libp2p `v0.57.1`; manifests/workflows nos SHAs P292 e `tools/mesh-architecture/src/sbom.rs` local.
- **Risco:** usar catálogo de produção como se fosse cache de teste completo; somar manifests isolados sem preservar seleção de pacote, features e unificação do workspace.
- **Aceite:** identificar comandos e dependências `dev` observáveis, delimitar o que o gerador emite e deixar um próximo passo reproduzível sem declarar builds ou suites concluídos.

## Perfis e evidências

| Candidato/pin | Perfil de teste consultado | Âncoras `dev` no manifest | Lacuna para P35 |
|---|---|---|---|
| FIPS `v0.5.3` | CI Linux: `cargo nextest run --all --profile ci`; também `cargo test --lib --features profiling` e um teste de biblioteca em `--release`. P310 propõe build de bins e exemplos. | Raiz: `tempfile`, `criterion` com `html_reports` e `tokio` com `test-util`. | O catálogo P218 é defaults normal/build. Nextest e exemplos precisam de dev-dependencies no perfil default; `profiling` habilita feature adicional. O teste release compartilha as dependências, mas usa artefatos/profile release próprios. Preservar lock, features e targets. O runtime real de 32 bits continua outro alvo, conforme P292/P313. |
| Freenet `v0.2.177` | CI primeiro faz `cargo build --locked`; a suite principal usa `cargo nextest run --workspace --exclude freenet-ping-types --no-default-features --features trace,websocket,redb,wasmtime-backend,testing,freenet/quic-panic-injection,freenet/test-network --profile ci` com filtros; uma suite test-network roda serialmente com a mesma seleção de features. | `crates/core/Cargo.toml` declara, entre outras, `arbitrary`, `proptest`, `criterion`, `httptest`, `rstest`, `turmoil`, `wat`, `testresult`, `test-log` e `opentelemetry_sdk` com `testing`. | O workspace inclui `crates/*`, apps e fixtures de integração. O BOM P217 é apenas `freenet@0.2.177`, defaults, normal/build; o manifest de core não representa sozinho o grafo da seleção workspace e seus testes. Scripts shell e ferramentas externas continuam fora do grafo Cargo. |
| rust-libp2p `v0.57.1` | P292 separa o perfil de produto `libp2p`, sem defaults, `noise,quic`, do teste do pacote Relay. O CI por crate usa `cargo test --package "$CRATE" --all-features`, que é outro perfil. | `libp2p/Cargo.toml`: `tokio`, `libp2p-mplex`, `libp2p-tcp` e `tracing-subscriber`. `protocols/relay/Cargo.toml` também declara `libp2p-swarm-test`, `quickcheck`, `libp2p-yamux`, `libp2p-ping` e outros. | P218 é somente o perfil normal/build `noise,quic`. É necessário separar o teste do pacote libp2p, a suite Relay e o CI `all-features`; não tratar uma seleção como cobertura das outras. |

As listas da tabela são dependências diretas observadas, não grafos transitivos completos. A seleção Freenet `--workspace` e seus filtros importam para o cache; o inventário do pacote core é apenas uma âncora para planejar a coleta. Os comandos e manifests foram lidos nos commits fixados: [FIPS Cargo.toml](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/Cargo.toml), [FIPS CI](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/ci.yml), [Freenet workspace](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/Cargo.toml), [Freenet core](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/Cargo.toml), [Freenet CI](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/.github/workflows/ci.yml), [libp2p package](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/libp2p/Cargo.toml), [Relay package](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/relay/Cargo.toml) e [CI libp2p](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/.github/workflows/ci.yml).

## Limite verificado no gerador local

Leitura estática de `tools/mesh-architecture/src/sbom.rs` confirma que a CLI aceita um único `PACKAGE@VERSION`, alvo e features; a chamada `cargo tree` fixa `--edges normal,build`. O montador exige uma única raiz e grava no CycloneDX que `dev` está excluído. Portanto, a ferramenta atual não emite os perfis `dev` e rejeita diretamente uma árvore workspace com várias raízes. Isso limita a geração do artefato, não prova falta ou falha de dependências nos candidatos.

P35 ainda não tem SBOM dev completo para nenhum dos três pins. A extensão necessária deve decidir como representar tipos de aresta e múltiplas raízes sem perder o perfil de features/unificação da invocação real. Para Freenet, gerar BOM de `crates/core` isoladamente não basta para alegar cobertura de `nextest --workspace`; o comando, os membros selecionados, as features e o resultado da resolução precisam permanecer vinculados no recibo. Manter o artefato normal/build P217/P218 inalterado como evidência de produção.

P315 refina a coleta para combinar Package IDs de metadata com seleção/exclusões de `cargo tree`, rejeitar colisões, preservar edge kinds num sidecar e produzir BOM por root real. O atlas existente aceita exatamente três perfis, portanto o corpus workspace precisa de fluxo de ingestão próprio. Isso permanece proposta, sem implementação ou comparação com árvores reais. [P315](A00-P315-CARGO-METADATA-WORKSPACE-DEV-GRAPH-DESIGN-2026-12-14.md).

P315 refina a coleta: usa Package IDs de metadata para identidade e preserva seleção/exclusões através de `cargo tree`, com um BOM por pacote raiz. Como metadata não representa a exclusão do job por si só, a seleção e as closures precisam ser reconciliadas antes de considerar o catálogo completo. [P315](A00-P315-CARGO-METADATA-WORKSPACE-DEV-GRAPH-DESIGN-2026-12-14.md).

## Próxima coleta e limites

1. Preparar extensão documentada do gerador para indicar `dev` e distinguir um perfil de pacote de um perfil workspace/múltiplas raízes; não substituir os BOMs existentes.
2. Gerar um catálogo separado para cada comando/feature/target selecionado em P292/P310, a partir dos clones e locks fixados, em host de coleta identificado e com dependências já em cache.
3. Conciliar o catálogo com o comando exato: para Freenet, preservar `--workspace`, exclusão, features e filtros; para libp2p, manter o perfil `noise,quic`, Relay e CI `all-features` separados; para FIPS, incluir exemplos, Nextest, `profiling`, o teste de library em release e o perfil runtime 32-bit quando definido.
4. Registrar toolchain geradora e toolchain do candidato separadamente, como P313 já exige. Nenhum catálogo `dev` foi emitido nesta revisão.

Nenhum teste, build, script ou runtime foi executado; nenhuma dependência upstream foi compilada. Não houve mudança de código, dependência, snapshot, ADR, seleção ou arquitetura. P35 segue sem host aceito, cache congelado ou execução; Gate A00 permanece PENDENTE. [P313 — cobertura de SBOM](A00-P313-SBOM-TEST-PROFILE-COVERAGE-2026-12-14.md) · [P35 — matriz de bancada](A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md) · [P292 — plano comparativo](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md).
