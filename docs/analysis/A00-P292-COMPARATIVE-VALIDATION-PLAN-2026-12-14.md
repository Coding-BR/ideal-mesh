# A00 P292 — plano de validação por perfil e risco

Data: 14/12/2026. **Plano documental; nenhum teste, build ou benchmark foi executado. Gate A00 continua PENDENTE.**

## Adendo P492 — fixture de sessão

A [fixture](../../tools/mesh-lab-observe/experiments/p492/README.md) prepara o teste de replay autenticado da sessão com e sem AAD. A execução no pin e a cobertura do worker FMP seguem pendentes.

## Adendo P491 — teste da janela FIPS

A [fonte de integração](../../tools/mesh-lab-observe/experiments/p491/README.md) prepara os testes de estado FIP-01. A CI executa um substituto sintético em ARM32. A execução com o candidato e as verificações autenticadas Noise/FMP continuam pendentes.

## Adendo P490 — cobertura declarada de FIP-04

O [revisor de recibos](A00-P490-FIPS-RECEIPT-CASE-COVERAGE-2026-12-15.md) exige FIP-04 no schema 3 para FIPS. O schema 2 permanece legível com FIP-04 não avaliado. A execução do caso e a revisão independente continuam pendentes.

## Adendo P488 — ordem de processamento do worker

O [intercalamento P488](A00-P488-FIPS-RX-WORKER-INTERLEAVING-2026-12-15.md) delimita a hipótese P487 com a prioridade do RX e a conclusão de jobs durante o handler de reinício. A execução no pin continua pendente.

## Adendo P487 — resultado do worker após troca de sessão

O [ensaio proposto](A00-P487-FIPS-WORKER-SESSION-LIFETIME-2026-12-15.md) cobre a vida útil de resultados FMP na fila durante desconexão, rekey e reutilização de índice. A hipótese é estática e a execução do candidato permanece pendente.

## Adendo P486 — sequência válida de replay

Os vetores de estado recomendados para P292-FIP-01 são os da [versão 2](A00-P486-FIPS-REPLAY-CHECKED-VECTORS-2026-12-15.md). Eles verificam a precondição de check antes de accept. A versão 1 inclui chamadas diretas fora do fluxo normal do pin. A autenticação e a execução no candidato seguem pendentes.

## Adendo P423 — notas provisórias v0.5.4 não substituem critérios do pin

Em 15/12/2026, as notas FIPS v0.5.4 em `master` (`5bdff67513cf88362f11242eae9196562b9999ca`) seguem provisórias; não há tag v0.5.4 e a página de releases ainda indica v0.5.3 como Latest. O relato de replay de `msg1` trata de peering, não da ReplayWindow Noise ARM32 de FIP-01; a redução do custo de `msg2` forjado não mede o bucket/retries/refill multi-peer de rekey de FIP-02; e as notas não descrevem counters/nonce/cutover de FIP-03. Nenhum critério ou pin é alterado por este cruzamento documental. Ver [P423](A00-P423-FIPS-V054-PROVISIONAL-NOTES-P292-CROSSWALK-2026-12-15.md).

## Adendo P372 — sequência ARM32 do caso FIP-01

P369 confirmou que `REPLAY_WINDOW_SIZE` no pin `v0.5.3` é 2048, não 8192. O caso de estado da janela foi corrigido para aceitar counters `0` e `2048`, depois `2^32 + 1`, e verificar que `0` continua rejeitado. Em seguida, as fixtures autenticadas confirmam a mesma decisão nos caminhos Noise/FMP. O counter intermediário permite que o `shift` da aceitação alta ultrapasse 2048 mesmo após a conversão ARM32; sem ele, esse próprio `shift` vira 1 e a bitmap não é limpa. P372 substitui a sequência anterior para o plano atual; P292 continua sendo evidência histórica do planejamento original.

## Adendo P373 — regressões separadas para os três narrowing

P373 propõe que a implementação compare `diff`/`shift` em `u64` com `REPLAY_WINDOW_SIZE as u64` antes do cast e só converta valores `< 2048`. Para não deixar um caminho sem cobertura, executar três casos de estado: `accept(0), accept(2048), accept(2^32+1), !check(0)` para o alias de `check`; `accept(0), accept(2^32+1), check(2^32)` para garantir reset da bitmap no salto; e após `accept(0), accept(2048), accept(2^32+1)`, chamar diretamente `accept(0)` e verificar que `check(2^32)` permanece verdadeiro. Repetir com `usize::BITS == 32` e controle 64-bit. As fixtures Noise/FMP autenticadas e o caso de AEAD inválida continuam separados. Os casos são critérios propostos; não foram executados e não validam correção upstream. [P373](A00-P373-FIPS-MAINT-ARM32-REPLAY-NARROWING-REMEDIATION-2026-12-14.md).

## Adendo P374 — tamanho da janela específico por branch

P374 confirma `REPLAY_WINDOW_SIZE = 8192` no `master` `b3f8910`, cuja `ReplayWindow` foi movida para `crates/fips-core/src/noise/replay.rs`; `v0.5.3` e `maint` observado usam 2048. Os três casts antes do limite continuam em `master`. Ao aplicar os casos do P292 ao branch móvel, usar `W` da constante desse branch: `0, W, 2^32+1`, replay de `0`; os casos separados para o narrowing de `shift` e do ramo antigo de `accept` também usam `W` onde cruzam o limite. Os testes atuais têm casos de boundary e `accept` fora da janela, mas não o alias; o job armv7 da CI executa apenas Clippy. Nenhum teste ARM32 foi executado. [P374](A00-P374-FIPS-MASTER-ARM32-REPLAY-REBASELINE-2026-12-14.md).

## Adendo P347 — scripts de build Freenet v0.2.177

P347 fecha o crosswalk de 55 scripts de dependências no perfil Linux normal/build: 51 em P233 (49 byte a byte, dois normalizados) e quatro fora do índice (object/redb byte a byte; serde/serde_core após normalização LF). P234 resolve os membros submodule dos archives de lzma, jemalloc e zstd; P235/P242 mantêm em aberto a proveniência dos 106 membros `pregenerated/` do archive `ring`. O `build.rs` raiz também consulta Git e admite overrides de versão/estado; seu `BUILD_TIMESTAMP` usa `SOURCE_DATE_EPOCH` ou o relógio atual. O recibo P35 deve fixar ou registrar esses valores, preservar `.git` ou declarar overrides, registrar wrappers e `ISLE_SOURCE_DIR`, limpar `JEMALLOC_OVERRIDE` e manter ausentes `JEMALLOC_SYS_RUN_JEMALLOC_TESTS`/`FREENET_REGEN_FLATBUFFERS` no perfil padrão. Nenhum script/build/teste foi executado. [P347](A00-P347-FREENET-BUILD-SCRIPT-SOURCE-CROSSWALK-2026-12-14.md) · [P348](A00-P348-FREENET-NATIVE-ARCHIVE-FOLLOWUP-2026-12-14.md).

## Adendo P348 — membros residuais dos crates nativos

P234 carrega os submódulos fixados e reproduz byte a byte os archives de `lzma-sys`, `tikv-jemalloc-sys` e `zstd-sys`; suas diferenças P233 eram ausência dos membros vendorizados no fetch sem submódulos. Para `ring@0.17.14`, P235 lista 106 arquivos `pregenerated/` somente no `.crate`; P242 vincula o conjunto ao modo de geração documentado, mas não à execução de publicação. O checksum Cargo P219 fixa o archive consumido; a reprodução integral do `.crate` a partir do commit limpo fica como critério separado a explicitar em P35. [P348](A00-P348-FREENET-NATIVE-ARCHIVE-FOLLOWUP-2026-12-14.md).

## Adendo P349 — build scripts rust-libp2p v0.57.1

P349 fecha 28/28 entrypoints de dependências no perfil Linux normal/build: 25 matches byte a byte em P233, um normalizado em P233 e dois scripts Serde normalizados em P345. P219 revalida os 195 archives registry; o pacote raiz e os dez crates locais não têm build script. A busca lexical não encontra assinatura direta de rede, mas 12 scripts mencionam APIs de processo e seis wrappers Rust. P234 reproduz o archive aws-lc-sys com seu submódulo pinado. ring conserva 106 membros pregenerated/ sem recibo de publicação, embora o checksum do .crate usado esteja fixado por P219. Antes da bancada, registrar wrappers e selecionar/documentar a rota AWS-LC, suas ferramentas e variáveis de ambiente. Nenhum build, teste ou script foi executado; P35 e Gate A00 permanecem pendentes. [P349](A00-P349-RUST-LIBP2P-BUILD-SCRIPT-SOURCE-CROSSWALK-2026-12-14.md) · [P234](A00-P234-SUBMODULE-CARGO-ARCHIVE-RECONCILIATION-2026-12-13.md) · [P348](A00-P348-FREENET-NATIVE-ARCHIVE-FOLLOWUP-2026-12-14.md).

## Adendo P350 — pin e escopo do interop rust-libp2p

P350 recupera nos logs do run P300 a revisão f5a4177001670e956befacc63c3fc97ab8d0a44e de libp2p/test-plans, apesar do workflow usar @master. A action e seus inputs permitem reconstruir estaticamente 216 specs do sabor native: 86 TCP, 84 WebSocket, 23 QUIC v1 e 23 WebRTC direct. A action classifica QUIC v1 como standalone; esses specs não combinam Noise/TLS nem muxer. Os dois builds de imagem falharam na preparação Cargo/cargo-chef por edition 2024 e os passos Run tests foram pulados; a contagem não é execução. Fixar também Node e revisar a imagem antes de repetir. P292-LIB-03 permanece aberto. [P350](A00-P350-RUST-LIBP2P-INTEROP-ACTION-PIN-RECONCILIATION-2026-12-14.md) · [P300](A00-P300-RUST-LIBP2P-NOISE-QUIC-INTEROP-COVERAGE-2026-12-14.md).

## Adendo P314 — perfis de dependências dev

P314 confirma que P217/P218 não bastam para cache de testes: FIPS tem perfis Nextest, `profiling` e exemplos; Freenet testa um workspace com seleção própria de features e uma fase test-network serial; rust-libp2p separa o perfil P25, Relay e CI `all-features`. O gerador SBOM atual fixa `normal,build`, aceita uma raiz e não consegue representar diretamente o workspace Freenet. Inventários diretos de manifest não equivalem aos grafos transitivos. Nenhum BOM de teste foi gerado. [P314](A00-P314-P35-DEV-SBOM-GENERATOR-COVERAGE-2026-12-14.md).

## Adendo P315 — fonte para coleta workspace/dev

Cargo metadata expõe Package IDs, `dep_kinds` e features; `cargo tree` expõe a seleção `--workspace`/`--exclude` e features por invocação. A extensão proposta usa IDs para mapear componentes, preserva a seleção da suite, mantém edge kinds num sidecar e não inventa edge entre roots. O atlas atual aceita exatamente três perfis; o conjunto de roots Freenet exige fluxo próprio. Ainda não há saída produzida nem compatibilidade de schema verificada. [P315](A00-P315-CARGO-METADATA-WORKSPACE-DEV-GRAPH-DESIGN-2026-12-14.md).

## Adendo P318 — registrar features resolvidas por pacote

A inspeção do gerador revela que metadata é invocado sem flags de feature/plataforma, `cargo tree` fixa normal/build e imprime só `{p}`, e o CycloneDX não registra features ativas nos componentes. Para o perfil P35, separar flags solicitados de features por pacote observadas sob a seleção Cargo, guardar kinds/targets no sidecar e não chamar a saída do tree de grafo exato de unidades compiladas: o Cargo Book a descreve como aproximação de `cargo test`. Reconciliar no Cargo 1.94.1/1.95.0 usado pelos pins, pois metadata não aplica `--exclude`. Sem código ou teste; nem saída de candidato foi gerada. [P318](A00-P318-SBOM-WORKSPACE-FEATURE-PROVENANCE-GAP-2026-12-14.md).

## Adendo P319 — árvore dev combinada nos Cargos dos pins

Nos commits FIPS/Freenet fixados, coletas offline/locked com Cargo 1.94.1/1.95.0 compararam a árvore combinada `normal,build,dev` com a união de `normal,build` e `dev`. FIPS: 326 contra 306 chaves `name@version`, 20 ausentes e cinco divergências de feature. Freenet: 537 contra 485, 52 ausentes e 15 divergências. Metadata Freenet lista 19 membros, enquanto a seleção tree P292 exclui um e emite 18 roots. Isso refuta usar a união filtrada como closure/feature set. Host Windows→alvo Linux e mapeamento metadata por target/kind continuam sem reconciliação completa; não houve build/teste nem validação Linux nativa. [P319](A00-P319-CARGO-TREE-EDGE-KIND-UNION-RECHECK-2026-12-14.md).

## Adendo P320 — reconciliação parcial metadata/tree

Para Freenet .177 com flags P292, a árvore combinada de 18 roots foi cruzada com metadata filtrado para host Windows e Linux: os 1.690 pares source→dependency→kind observados tiveram correspondência, sem colisões `name@version`. Seis arestas são host-only, 70 Linux-only e 1.614 comuns. O metadata ainda oferece várias expressões `target` para 31 pares selecionados e, em 16 grupos par+kind da árvore (23 no metadata host+Linux inteiro), múltiplos predicates; isso não fecha o sidecar nem transforma o perfil em coleta P35. Host Linux nativo e decisão de cfg continuam pendentes. [P320](A00-P320-CARGO-TREE-METADATA-EDGE-KIND-RECONCILIATION-2026-12-14.md).

## Adendo P321 — host=alvo em container Linux

A repetição Cargo 1.95.0 no Docker Desktop Linux/WSL2 mantém os 18 roots da seleção P292 e concilia 1.686 arestas tipadas. Frente ao tree Windows→Linux, remove seis arestas e três nós Windows-only, adiciona duas arestas de build Linux; as features dos 534 nós comuns não mudam. Isso não aprova o host P35, e os predicates `target` ainda precisam ser avaliados. [P321](A00-P321-CARGO-LINUX-CONTAINER-HOST-TARGET-RECONCILIATION-2026-12-14.md).

## Adendo P322 — cfg ativa para Linux GNU

No perfil P292/Freenet Linux x86_64 GNU, os 1.686 pares+kind têm declaration target ativa. Quatorze dos 16 grupos com predicates múltiplos reduzem a uma condição ativa; dois pares `freenet-stdlib → serde_with` mantêm `*` e `cfg(any(unix, windows))` verdadeiros. A política de proveniência dessas duas declarações segue antes do sidecar. [P322](A00-P322-CARGO-TARGET-CFG-PREDICATE-RESOLUTION-2026-12-14.md).

## Adendo P316 — fixação da ferramenta Nextest

Nos dois pins, a CI instala Nextest por action, mas não declara a versão/hash do executável. FIPS fixa a action por SHA; Freenet usa `@v2`. Os perfis `.config/nextest.toml` aplicam retries/timeouts e grupos próprios, portanto o recibo P35 precisa de binário pré-posicionado com versão/SHA, hash da configuração e comando/filtros; não basta o Cargo.lock. [P316](A00-P316-NEXTEST-TOOL-PIN-REPRODUCIBILITY-2026-12-14.md).

## Adendo P317 — versões observadas em runs históricos

Os logs públicos consultados registram Nextest 0.9.143 no job FIPS e 0.9.152 no job Freenet; os archives Linux x86_64 GNU tiveram SHA-256 `66786b9abe23920d022a182d1416b1bbc8130dd4872a9553d76985a1708dcd1e` e `d039b43c3e0958441b6ad0a39c8884d018b3d2e8fb9928f209074b1100b5e17a`, respectivamente. Ambos ainda pediram `latest`, então esses dados não pinam futuras execuções. A versão FIPS antecede a correção 0.9.150 para o caminho `--rerun` com portable recordings; os comandos P292 não usam esse caminho. P35 deve registrar se reproduz o Nextest histórico ou escolhe versão corrigida divergente. [P317](A00-P317-NEXTEST-HISTORICAL-CI-VERSIONS-2026-12-14.md).

## Adendo P310 — pré-requisitos de build FIPS

A leitura do pin confirma que Linux GNU ativa BlueZ/DBus mesmo com default=[]; o runner CI instala libdbus-1-dev. O build.rs chama Git para versão/dirty. ci-local.sh --build-only inclui sudo nft -c e não impõe offline/locked. O comando candidato a P35 é CARGO_NET_OFFLINE=true cargo build --release --bins --examples --frozen, após preposicionar toolchain 1.94.1, DBus/pkg-config, cache de dependências normais e dev exigidas pelos exemplos, e metadados Git. Nada foi executado. [P310](A00-P310-FIPS-NATIVE-BUILD-ENTRYPOINT-P35-REVIEW-2026-12-14.md).

## Adendo P311 — scripts transitivos do build FIPS

O grafo Linux normal/build alcança rustables → bindgen → clang-sys: o primeiro gera bindings dos headers UAPI Linux e exige libclang compartilhada. ring e secp256k1-sys compilam C via cc; ring no archive do registry usa assembly pré-gerados para Linux x86_64, sem Perl/NASM nesse caminho. Acrescentar compilador/linker, libclang e headers ao preparo P35. A varredura restante de scripts não foi fechada; nenhuma execução. [P311](A00-P311-FIPS-NATIVE-BUILD-DEPENDENCY-SCRIPTS-2026-12-14.md).

## Adendo P312 — proveniência dos bindings rustables

Cargo.lock fixa bindgen 0.72.1 e clang-sys 1.9.1, mas não os headers UAPI do host nem a biblioteca libclang. rustables gera sys.rs em OUT_DIR desses inputs. O recibo de P35 deve incluir pacote/versão e hashes de headers, caminho/versão/hash de libclang, BINDGEN_EXTRA_CLANG_ARGS e qualquer variante específica de alvo, além do hash do sys.rs. Não houve geração ou comparação; é uma lacuna de proveniência, sem incompatibilidade demonstrada. [P312](A00-P312-RUSTABLES-BINDGEN-INPUT-PINNING-2026-12-14.md).

## Adendo P313 — cobertura SBOM para exemplos e testes

P217/P218 cobrem as arestas normal/build e excluem dev. Como Cargo usa dev-dependencies em exemplos e testes, o comando P310 com --examples e as suites P292 exigem inventário/cache suplementar. O teste de runtime FIPS com usize de 32 bits também precisa de alvo e catálogo próprios. P35 não deve considerar os SBOMs de produção prova de cache completo para esses ensaios. [P313](A00-P313-SBOM-TEST-PROFILE-COVERAGE-2026-12-14.md).

## Adendo P344 — triagem dos scripts de build FIPS

P344 identifica 43 entrypoints de dependências no grafo normal/build FIPS: 41 estavam no índice P233 e os de `serde`/`serde_core` foram lidos dos archives com hashes P219 porque a comparação upstream falhou por dependências yanked. A busca textual não achou assinatura direta de rede, mas 17 scripts têm referências a APIs de processo e sete mencionam `RUSTC_WRAPPER`. O recibo P35 precisa fixar ou excluir explicitamente wrappers; a triagem não substitui revisão completa nem prova segurança/egress. [P344](A00-P344-FIPS-BUILD-SCRIPT-STATIC-SCREEN-2026-12-14.md).

## Adendo P345 — reconciliação pontual de `serde` build scripts

P345 compara `serde/build.rs` e `serde_core/build.rs` dos archives P219 ao commit/path VCS pinado e encontra texto idêntico após normalização LF. Isso fecha somente esses dois arquivos; `cargo package` e a comparação integral dos dois crates continuam pendentes em P233 por dependências yanked. [P345](A00-P345-SERDE-BUILD-SCRIPT-PIN-COMPARISON-2026-12-14.md).

## Adendo P346 — crosswalk source/archive dos build scripts

P346 agrega 41 resultados por arquivo do P233 (39 byte a byte, dois normalizados) e os dois scripts de serde comparados por P345. Os 43 entrypoints têm correspondência no source pinado. Diferenças e falhas de empacotamento no nível de alguns crates seguem abertas; o resultado não prova segurança do script nem aceitação de P35. [P346](A00-P346-FIPS-BUILD-SCRIPT-SOURCE-CROSSWALK-2026-12-14.md).

## Objetivo, escopo, riscos e aceite

**Objetivo:** transformar P291 e a bancada P35 em uma sequência reproduzível de validação dos pins de referência, com testes específicos para os riscos já identificados.

**Escopo:** perfis de referência Linux x86_64 e suites/casos dirigidos dos três comparadores prioritários; ARM32 para o caso FIPS; instaladores e atualização do Freenet; transporte/Relay no rust-libp2p. As consultas de código desta rodada foram read-only nos SHAs fixados abaixo. Branches móveis e PRs são evidência suplementar, nunca substituem os pins de release.

**Riscos:** executar build ou instalador com efeitos no host/rede, confundir cross-compilation com runtime, tratar suite parcial como completa e comparar candidatos que ocupam camadas diferentes como se fossem substitutos equivalentes.

**Interfaces afetadas:** somente documentação A00. Nenhum código, dependência, chave, política de confiança, ADR ou snapshot foi alterado.

**Aceite do plano:** cada perfil tem pin, configuração, comandos de referência, caso de segurança/funcionalidade, condição de aprovação e recibo esperado; lacunas e exclusões de CI estão explícitas; execução fica condicionada à revisão do código/entrypoints e à bancada isolada P35.

## Perfis de referência e limites de comparação

| Candidato e papel | Pin para a primeira rodada | Perfil de referência | Base de teste inspecionada |
|---|---|---|---|
| **FIPS** — daemon/roteamento IP e transportes | `v0.5.3`, `f4a5b4a8e61e340e6be7551608109a5c399f8353` | Linux x86_64, features default; teste adicional com semântica real `usize` de 32 bits. | Replay window em `src/noise/replay.rs` e `src/noise/tests.rs`; CI Linux executa Nextest; Android armv7 executa Clippy da biblioteca. [Código e testes](https://github.com/jmcorgan/fips/tree/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise) · [CI](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/ci.yml#L185-L220). |
| **Freenet core** — rede de serviços/contratos, não roteador IP | `v0.2.177`, `725d894a545d5c80abed12f53253413d800f336f` | Linux x86_64 nativo e perfil default de runtime; jobs/features de teste registrados separadamente do perfil de produção. | Nextest do workspace; auto-testes shell de release/update; `test-install-sh.sh` testa helpers de checksum/assinatura e probes de serviço em ambiente simulado; não executa instalação completa. O self-test espera aviso e retorno 0 para uma assinatura de 64 bytes sem OpenSSL 3, sem verificar sua autenticidade; `install.sh` retorna sucesso nesse ramo e chama o helper antes de baixar os binários, seguindo então para checksum do mesmo manifesto. [Self-test](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/scripts/test-install-sh.sh#L653-L669) · [Helper](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/scripts/install.sh#L391-L421) · [Chamada no fluxo](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/scripts/install.sh#L1317-L1347). [CI](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/.github/workflows/ci.yml#L1275-L1280) · [teste do instalador](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/scripts/test-install-sh.sh#L1-L45). |
| **rust-libp2p** — biblioteca de transporte/Swarm, não daemon completo | `v0.57.1`, `2fed78f074af91e0c7440eedd08b8f898ad4a3fe` | Perfil P25 `libp2p`, sem defaults, features `noise,quic`; suite adicional do crate Relay. | CI testa cada crate publicado com `--all-features`, que não equivale ao perfil P25. Relay contém testes de reserva e conexão; limites N+1 e política de renovação precisam de casos dirigidos. [Manifest do perfil](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/libp2p/Cargo.toml#L1-L80) · [testes Relay](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/relay/tests/lib.rs#L42-L120) · [CI por crate](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/.github/workflows/ci.yml#L18-L49). |

Os papéis são diferentes: resultado de FIPS não mede contratos Freenet, e nenhum dos dois fala diretamente o protocolo do rust-libp2p. Comparação deve responder requisitos por camada (roteamento IP, serviços/contratos, transporte/Swarm); não haverá teste de interoperabilidade cruzada entre protocolos incompatíveis nem um placar único antes de requisitos/pesos aprovados. P25/P35 fornecem o perfil Linux inicial; P265/P217 fixam Freenet `v0.2.177` como baseline nativo atual, preservando `v0.2.176` como histórico. [P35 — bancada](A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md) · [P265 — pins](A00-P265-GATE-READINESS-REBASELINE-2026-12-14.md).

## Comandos de referência encontrados nos pins

Esses comandos descrevem o que o plano pretende repetir após a preparação e revisão da bancada. Não foram executados nesta rodada.

**FIPS `v0.5.3`:** o job unitário Linux usa `cargo nextest run --all --profile ci`; o job Android configura `armv7-linux-androideabi`, mas só executa `cargo ndk ... clippy --lib`. A regressão P290 requer execução de teste real em alvo de 32 bits; cruzar ou compilar a biblioteca não satisfaz esse requisito. [Workflow unitário](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/ci.yml#L320-L399) · [replay e cobertura atual do release](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/tests.rs#L285-L430) · [recheck do `master`](A00-P290-FIPS-ARM32-REPLAY-CURRENT-CI-RECHECK-2026-12-14.md).

**Freenet `v0.2.177`:** o job principal executa Nextest do workspace com features de teste específicas e filtros; o workflow tem outros jobs/suites para simulações e cenários excluídos desse comando. Rodar só a linha principal não equivale ao workflow inteiro. A CI chama `sh scripts/test-install-sh.sh`; esse self-test cobre helpers de checksum/assinatura e probes substituídos, mas não executa o fluxo completo do instalador nem prova ausência de efeitos no sistema quando a autenticação falha. No caminho sem OpenSSL 3, `verify_manifest_signature` retorna sucesso para assinatura de 64 bytes sem validação criptográfica, e o instalador chama essa função antes dos downloads; isso não satisfaz o P149-C2, que exige falha quando não há autenticidade verificável. Também há testes de gate de `.sigset` e canário de auto-update, que não substituem a matriz C1–C8 de instalação/recovery. [Installer self-test na CI](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/.github/workflows/ci.yml#L511-L514) · [gate de assinatura](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/scripts/release-sigset-gate_test.sh#L1-L40) · [canário e CI](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/scripts/auto-update-canary_test.sh#L20-L25) · [critérios P149](A00-P288-P149-BOOTSTRAP-CLOSURE-CRITERIA-2026-12-14.md).

**rust-libp2p `v0.57.1`:** referência do CI por crate: `cargo test --package "$CRATE" --all-features`, seguido de build sem defaults; o plano também deve testar o perfil P25 `libp2p --no-default-features --features noise,quic` e o crate Relay. All-features e perfil de produto são resultados separados. [CI](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/.github/workflows/ci.yml#L44-L49) · [testes existentes](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/relay/tests/lib.rs#L42-L120).

## Matriz de casos e critérios de aprovação

| ID | Perfil e caso | Evidência exigida para aprovar | Bloqueio se falhar |
|---|---|---|---|
| **P292-COM-01** | Build e suite baseline para cada pin/perfil acima; repetir com toolchain, features e lockfile registrados. | Build/teste vinculados ao SHA e ao alvo; nenhum arquivo inesperado no checkout; recibo com hashes de fonte/lock/snapshot, imagem, ferramentas, comando, resultado e artefatos. | Fonte divergente, rede sem bloqueio, toolchain não fixada, mudança inesperada ou suite incompleta deixam o candidato como **não validado**. |
| **P292-FIP-01** | Replay unitário ARM32: aceitar counter `0` na janela, aceitar `2048`, aceitar `2^32 + 1` e verificar que `0` continua rejeitado. Usar `REPLAY_WINDOW_SIZE = 2048`; manter os testes de duplicata/borda existentes. | A regressão deve falhar no comportamento defeituoso em `usize::BITS == 32` e passar após a correção revisada; registrar alvo/runtime e largura de `usize`. Depois, fixtures autenticadas Noise e FMP confirmam a rejeição nos caminhos após AEAD, sem confundir replay com bypass de autenticação. | Cross-compilation/Clippy ou simulação somente em `usize` de 64 bits não fecha este caso. Também verificar que ciphertext/tag inválido não avança a janela. Não se conclui alcance por peer honesto sem medição separada. |
| **P292-FIP-02** | Multi-peer FMP: peers estabelecidos, burst simultâneo de rekey/retries, perda seletiva de `msg1`/resposta, bucket compartilhado, refill/backoff e heartbeat. | Relógio do refill no mesmo HandshakeRateLimiter e entrega controláveis; contadores de admitidos/recusados; demonstrar recusa temporária e progresso após refill, sem sessão presa nem liveness inferida apenas por heartbeat. O now_ms da escada não controla Instant::now do bucket; ver P383. Na fixture hub-spoke, conferir que o rekey usa o `current_addr` do peer e chega com essa origem ao bucket EstablishedLink; P394/P395 confirmam a rota somente no harness loopback. Não misturar o relógio fake com helpers que ainda chamam `Instant::now()`; ver P396. Fazer perda seletiva pelas filas e considerar que a limpeza atual não desregistra a registry loopback; ver P397. O teste de par que recupera o msg2 perdido é controle, não prova disputa/refill multi-peer; ver P398. P399 propõe uma agenda T0–T4 para espaçar os retries, separar perda antes do handler e prever os deltas do limiter; continua sem execução ([relatório](A00-P399-FIPS-V053-FMP-RETRY-SPACING-TRACE-2026-12-15.md)). P400 confirma que a pending responder usa prazo de 120 s nos defaults e Instant real separado dos clocks de teste; evitar espera entre T0/T3 ([análise](A00-P400-FIPS-V053-RESPONDER-PENDING-HOLD-CLOCK-TRACE-2026-12-15.md)). P401 exige envelhecer os registros ActivePeer dos dois lados do hub-spoke (gates 30/10 s) e manter o hub enabled sem gatilho local ([análise](A00-P401-FIPS-V053-HUB-SPOKE-REKEY-AGE-PRECONDITION-2026-12-15.md)). P402 já incorporou essas condições aos roteiros detalhados P393/P399; fixture segue pendente ([relatório](A00-P402-FIPS-V053-MULTIPEER-FIXTURE-PRECONDITION-CONSOLIDATION-2026-12-15.md)). | Resultado só de teste unitário de bucket, retries em um único par sem o limiter compartilhado ou refill no limiter SessionSetup não cobre este critério. Ver P277–P280 e P382. |
| **P292-FIP-03** | FMP no release: separar gatilhos de tempo/mensagens do limite efetivo do nonce; observar contador local TX e counters RX, abandono de retries e cutover de epoch. Não usar soft/hard do master como semântica do pin. | No SHA fixado, fixtures da janela, recepção FMP autenticada, envio durante rekey sem resposta e cutover; runtime com `usize` de 32 bits para replay. Registrar epoch e counters antes/depois. Counter artificial via seam cobre o caminho, não a alcançabilidade natural. Exercitar `u64::MAX` nos guards TX inline e worker, separadamente da ReplayWindow RX; na fixture Node/UDP, provar `SendFailed` antes do worker dispatch e ausência de datagrama. | Cross-compilation, testes do core isolados ou somente em 64 bits não fecham o caminho de produção. Não extrapolar resultados do master nem transformar uma fixture seeded em prova de frequência operacional. [Refinamento P298](A00-P298-P292-FIP03-RELEASE-TEST-CRITERIA-REFINEMENT-2026-12-14.md) · [evidência estática P297](A00-P297-FIPS-V053-FMP-COUNTER-REKEY-REACHABILITY-2026-12-14.md) · [cobertura do limite terminal P384](A00-P384-FIPS-V053-SEND-NONCE-OVERFLOW-COVERAGE-RECHECK-2026-12-14.md) · [seam mínima de teste P385](A00-P385-FIPS-V053-NONCE-TEST-SEAM-PLACEMENT-REVIEW-2026-12-14.md) · [fixture Node P386](A00-P386-FIPS-V053-NODE-TX-NONCE-OVERFLOW-INTEGRATION-DESIGN-2026-12-14.md). |
| **P292-FRE-01** | Bootstrap Unix e Windows: sucesso válido; assinatura/manifest ausente, truncado, inválido, signer errado, hash/asset divergente, formato/algoritmo não suportado e verificador ausente. | Em VMs descartáveis por SO, checar código de saída e estado antes/depois: em cada caso negativo, nenhum binário instalado/substituído, serviço iniciado ou downgrade efetuado. No Unix, o caso “sem OpenSSL 3 + assinatura apenas com 64 bytes” deve falhar sob P149-C2, apesar do self-test atual esperar aviso/sucesso e o helper ser chamado antes do download. Testar o endpoint/mirror por blob após cada deploy candidato. | Funções helper ou simulação de decisão não substituem execução isolada do fluxo real. Windows precisa harness PowerShell/Authenticode próprio; não há evidência de Pester equivalente nos arquivos inspecionados. |
| **P292-FRE-02** | Upgrade/downgrade e recovery com chaves de teste, cobrindo versões antigas e trust sets híbridos; ensaio manual com artefatos recuperáveis. | Readback dos bytes finais, verificação por versões suportadas, signer de recovery obtido/autenticado por processo aprovado, rollback e cutoff registrados; nenhuma chave/semente de produção. Alinhar cada resultado aos P149-C1–C8. | CI do fluxo normal, runbook não executado ou teste com fixture sem caminho real de recuperação não fecha P149. |
| **P292-FRE-03** | Contratos/estado multi-peer e privacidade: churn, perda, rede parcial, contrato malformado/alto custo; telemetria em default e opt-out explícito. Estado Freenet é público por projeto; conteúdo privado exige cifra na aplicação. P302 mapeia a cobertura simulada existente e a lacuna do GET sob churn severo. P304 confirma que o workspace atual não tem runtime Ideal Mesh; os testes próprios são futuros e condicionados ao Gate A00/ADR. [P301 — confidencialidade](A00-P301-FREENET-V02177-CONTRACT-STATE-READ-ACCESS-RECHECK-2026-12-14.md) · [P302 — cobertura e CI](A00-P302-FREENET-GET-MULTIPEER-CHURN-COVERAGE-2026-12-14.md) · [P303 — telemetria e egress](A00-P303-FREENET-TELEMETRY-EGRESS-TEST-COVERAGE-2026-12-14.md) · [P304 — fronteira do runtime](A00-P304-IDEAL-MESH-RUNTIME-BOUNDARY-2026-12-14.md). | Após decisão A00/ADR e implementação do runtime/adaptador Rust: reaproveitar testes upstream de multi-peer, partição/heal, recuperação/convergência, precedência da configuração e worker de exportação com sink HTTP loopback. Acrescentar cenário Ideal Mesh com PUT/UPDATE durante partição e churn, readback exato por contrato após rejoin e limite pré-aprovado de sucesso/latência. Para conteúdo privado, usar marcador sintético; provar ausência em claro no armazenamento, replicação, logs e telemetria, que o destinatário com chave o recupera e que quem não tem a chave não o decifra. Acrescentar sink integrado no caminho release, opt-out observável, falha fechada para TOML compartilhado inválido e política testada de egress/allowlist. Verificar probes separadamente da telemetria principal. | A CI do pin passou a simulação selecionada e os testes existentes de configuração/exportação, mas não cobriu caminho de produção até sink nem controle de egress ou deployment do collector. O próprio workspace não tem app/runtime; evidência de aplicação depende de seleção Gate A00, ADR e implementação. GET sob churn severo fica em `nightly_tests` e só registra taxa, sem limiar; crash/recover simulado bloqueia mensagens, sem reiniciar processo. Transporte hop-by-hop não é E2EE. Não tratar a simulação upstream nem sucesso de release como prova do app, deployment ou SLO. O default ligado exige decisão compatível com G1 antes de adoção. |
| **P292-LIB-01** | Relay: `max_reservations` e `max_reservations_per_peer` nos limites `N-1`, `N`, `N+1`; repetir PeerId em conexões separadas. | Exatamente `N` reservas aceitas nos limites definidos, `N+1` recusada, estado liberado no close/expiração e limites globais/per-peer respeitados. Incluir o caso aberto por P266. | Teste happy path de reserva ou cenário `max_reservations=0` não prova a fronteira N+1. |
| **P292-LIB-02** | Renovação com cota global cheia e limiter por peer/IP esgotado ou próximo do refill, tanto default quanto config customizada. No pin v0.57.1, renovação ainda é recusada quando a cota global está cheia; com vaga, passa pelos limitadores e pode consumir tokens. | Política de produto decide previamente se renovação preserva slot e consome token; testes separados para cota cheia e buckets customizados (com vaga global), incluindo consumo parcial se limiter posterior recusar, retomada após refill e expiração. [P299 — semântica no pin](A00-P299-RUST-LIBP2P-V0571-RELAY-RENEWAL-PIN-REVIEW-2026-12-14.md) | Não assumir que #6849 está integrado ao pin; um teste apenas com defaults não fecha os overrides nem distingue a recusa global da recusa por taxa. |
| **P292-LIB-03** | Validar o perfil P25 exato sem defaults e separar interop QUIC v1 da interop Noise. No pin, QUIC usa a segurança própria do transporte; os casos Noise do harness amplo usam TCP/WebSocket. Run upstream do SHA passou `Test libp2p --all-features` e build sem features, mas não rodou o perfil exato; builds das imagens de interop falharam antes dos testes. | Build/teste do perfil exato; QUIC v1 com peer independente; Noise com transporte que o produto habilite. Registrar SHA, features, par, protocolo e versão do test plan (a ação upstream usa `@master`). Não contar Noise/TCP do harness se o perfil escolhido não habilitar TCP. [P300 — cobertura e runs](A00-P300-RUST-LIBP2P-NOISE-QUIC-INTEROP-COVERAGE-2026-12-14.md) | `--all-features`, arrays de capacidades ou ping único não provam o perfil mínimo nem cada pairing; imagem de interop que falha antes dos testes ou ausência de peer independente deixa interop pendente. |
| **P292-COM-02** | Desempenho por papel, topologia e perfil previamente fixados. | Antes da medição, registrar cargas, hardware, número de repetições, p50/p95, throughput, CPU, pico RSS, perda/churn e limites de aceitação; guardar logs brutos sem identificadores reais. | Sem requisito e limite definidos antes da medição, benchmark é apenas dado exploratório e não pontua candidato. |

Fuzzing de parsers/wire formats e entradas de manifesto/contratos entra após os alvos e harnesses serem revisados; fixar corpus/seeds e limites de tempo/memória. Sanitizadores ou verificadores de concorrência aplicam-se quando o alvo/toolchain permitir e devem constar do recibo. Não são substituídos por ausência de crash em uma sessão curta.

## Sequência de execução e portões

1. **Fixar requisitos e papel:** registrar quais capacidades do Ideal Mesh exigem roteamento IP, contratos/estado ou transporte; escolher requisitos eliminatórios e limites de desempenho antes de qualquer score. A matriz permanece N/D até essa decisão.
2. **Preparar laboratório P35:** imagem/VM descartável por digest; Linux x86_64 primeiro; cache completo antes de negar rede; saída de rede bloqueada no host; `CARGO_NET_OFFLINE=true`, `--frozen`/`--locked`; `HOME` e Cargo isolados; sem tokens, chaves reais, dados de usuários, root ou tráfego WAN. ARM32 é bancada separada.
3. **Revisar entrada antes de rodar:** fonte de cada script, build.rs, subprocessos, downloaders, instaladores e dependências; hashs dos artefatos auxiliares. Se qualquer efeito de host/rede não estiver isolado, parar e registrar lacuna, sem “tentar” o instalador.
4. **Rodar suites por pin:** reproduzir workflow relevante e seus jobs separados; anotar exclusões/filtros, flakes e tentativas. Em seguida executar os casos P292-COM/FIP/FRE/LIB e guardar recibos/logs sanitizados. Branches `master/main` e PRs, se necessários, ficam em rodadas adicionais com SHA e resultado próprios.
5. **Interop e benchmark por papel:** usar peers independentes, rede virtual local sem WAN e topologia controlada. Não combinar latências de contrato Freenet com throughput de roteamento IP ou custo de Relay em um número único.
6. **Decisão A00:** qualquer gate crítico ausente/falho mantém o candidato sem aprovação; revisão humana independente de segurança/licença, matriz pontuada com critérios aprovados e ADR de escolha/fallback precedem integração no núcleo.

P35 já define isolamento de dependências, ferramentas, cache, rede, área gravável e recibo. P292 complementa a bancada com casos de risco e critérios de resultado. Freenet P149-C1–C8 é a autoridade específica para fechar o bootstrap; esta matriz não altera os estados do P288.

## Resultado e limites

O plano está pronto para revisão, mas não significa que os candidatos foram construídos, testados, comparados ou aprovados. Os comandos acima foram lidos nos workflows fixados; os casos que não existem como teste upstream estão marcados como novos critérios e podem exigir uma mudança upstream ou harness local revisado. Não alterei nenhum candidato e não executei build, testes, scripts, instaladores, benchmark ou tráfego.

Sem mudança de notas, dependências, ADRs, snapshots ou arquitetura. Gate A00 permanece PENDENTE. Próxima autorização técnica continua sendo a revisão do laboratório/entrypoints e a definição dos requisitos de produto; a escolha de licença do repositório permanece decisão separada do titular (P289).

### Addendum P382 — relógio e identidade do limiter no P292-FIP-02

P382 confirma no pin v0.5.3 que o HandshakeRateLimiter de msg1 FMP é criado uma vez no Node e separa Stranger de EstablishedLink. O refill unitário usa thread::sleep; as integrações de retry/rekey revisadas dirigem um único par e perda de msg2, sem esgotar o bucket compartilhado. O teste integrado com relógio pausado, contador e progresso após refill usa SessionSetupRateLimiter, uma implementação por link e um handler distinto. Não o contar como cobertura do FMP. O cenário futuro deve controlar relógio e entrega no mesmo HandshakeRateLimiter, executar vários peers estabelecidos, distinguir perdas no transporte de recusas do handler e observar progresso útil, cutover e heartbeat após refill/backoff. Revisão estática, sem execução. [P382](A00-P382-FIPS-V053-REKEY-LIMITER-CLOCK-COVERAGE-RECHECK-2026-12-14.md).

### Addendum P383 — seam de relógio e observação em P292-FIP-02

No pin v0.5.3, TokenBucket oferece try_acquire_at(Instant), mas HandshakeRateLimiter::start_handshake usa try_acquire() com Instant::now. Node constrói os buckets antes dos testes e o handler retorna sem contador agregado quando há recusa. A escada de rekey já recebe now_ms; esse relógio não dirige refill. Para a futura fixture, P383 propõe clock e setter cfg(test) no wrapper, reancoragem de last_refill em ambas as classes preservando tokens, mais contadores de teste para admitted/RateLimit/PendingLimit. Testar vários peers estabelecidos através do mesmo Node, sem deixar PendingLimit mascarar RateLimit; controlar separadamente agenda e entrega; provar recuperação após refill com cutover e tráfego útil. É desenho estático, não patch nem resultado de teste. [P383](A00-P383-FIPS-V053-FMP-LIMITER-CLOCK-SEAM-DESIGN-2026-12-14.md).

### Addendum P392 — controles wire-level de classe do limiter FMP

A busca ampliada encontrou controles Node/UDP para a separação Stranger/EstablishedLink: três msg1 de origens sinteticamente mapeadas como EstablishedLink são respondidas mesmo com o bucket Stranger drenado; uma Stranger posterior recebe silêncio com o próprio bucket vazio. O burst EstablishedLink segue folgado e esses endereços não são peers ativos. Isso qualifica a cobertura de classificação, sem fechar competição multi-peer, recusa do bucket compartilhado, refill, perda seletiva, retry ou cutover do P292-FIP-02. Fixture fake-clock/multi-peer de P383 continua necessária. [P392](A00-P392-FIPS-V053-ESTABLISHED-LIMITER-INTEGRATION-RECHECK-2026-12-14.md).

### Addendum P393 — sequência de recuperação multi-peer do FMP

P393 fixa um hub e três spokes com links reais; uma rajada simultânea no hub com burst 1 deve produzir uma admissão e duas recusas `RateLimit`, sem `PendingLimit`. Retirar pacotes da fila permite separar perda antes do handler de recusa, e descartar msg2 permite testar resend da resposta retida. Refill no relógio do bucket e retry em `now_ms` separado devem levar todos os peers ao cutover, frames autenticados e heartbeat bidirecional. Contadores test-only no handler e seam clock em `HandshakeRateLimiter` continuam pré-requisitos; desenho sem execução. [P393](A00-P393-FIPS-V053-MULTIPEER-FMP-LIMITER-FIXTURE-TRACE-2026-12-14.md).

### Addendum P403 — ticks manuais no harness de P292-FIP-02

`run_tree_test_with_configs` cria `TestNode`s e não inicia `run_rx_loop`; portanto não há chamada periódica automática de `check_rekey` na fixture. A execução pode dirigir retries, ticks de lifecycle e entrega manualmente, desde que não inicie `Node::start`/`run_rx_loop`. `process_available_packets` captura o tamanho das filas no início de cada passe, preservando um salto por passe. Essa propriedade confirma a viabilidade de agendamento P399 no harness, mas não substitui a seam do limiter, o observador ou a execução multi-peer. Revisão estática; P292-FIP-02, Gate A00 e P35 permanecem pendentes. [P403](A00-P403-FIPS-V053-MULTIPEER-HARNESS-MANUAL-TICK-CONTROL-2026-12-15.md).

### Addendum P404 — configuração do hub responder em P292-FIP-02

O validador FIPS v0.5.3 aceita `after_secs = after_messages = u64::MAX` e o builder permite overrides do bucket EstablishedLink. Na fixture curta, esses thresholds suprimem triggers locais ordinários; por usarem comparação `>=`, confirmar no observador/pacotes que o hub não inicia msg1. Definir explicitamente `established_handshake_burst = Some(1)` e `established_handshake_rate = Some(1.0)`, sem depender de valores derivados. Evidência estática; nenhum teste executado. [P404](A00-P404-FIPS-V053-HUB-RESPONDER-CONFIG-VALIDITY-2026-12-15.md).

### Addendum P405 — decisão observável no mesmo limiter de P292-FIP-02

Incrementar contadores de teste no resultado de `HandshakeRateLimiter::start_handshake`, após a classificação e no mesmo wrapper chamado por `handle_msg1`. A classe/resultados são enums pequenos; dispatch sequencial com `&mut self` permite counters locais ao limiter sem atomics/locks. Capturar baseline depois do setup e os deltas por pacote/fase; só contar chamadas ao handler real durante T0–T4, correlacionando cada delta com a origem atualmente processada. A perda pré-handler fica sem delta; `RateLimit` e `PendingLimit` ficam distinguíveis; admissão continua sendo pré-autenticação. Desenho estático, sem patch/execução. [P405](A00-P405-FIPS-V053-FMP-LIMITER-TEST-OBSERVER-PLACEMENT-2026-12-15.md).

### Addendum P406 — domínio do relógio fake de P292-FIP-02

Depois de convergir a topologia, ativar o relógio uma vez e reancorar somente `last_refill` nos buckets Stranger/EstablishedLink, preservando os tokens; cada avanço posterior muda apenas o `Instant` fake que `start_handshake` encaminha a `try_acquire_at`. Não reancorar em cada T nem consultar helpers que usam `Instant::now()`/reset enquanto o domínio fake estiver ativo. O clock do bucket não muda idade dos peers, hold real de pending ou `now_ms` dos retries. Análise estática; sem seam/fixture executada. [P406](A00-P406-FIPS-V053-FMP-FAKE-CLOCK-REANCHOR-AND-ADVANCE-SEMANTICS-2026-12-15.md).

### Addendum P407 — driver de retry e perda pré-handler em P292-FIP-02

`resend_pending_rekeys(now_ms)` avalia `needs_msg1_resend` e o core produz no máximo uma ação por candidato/chamada, com deadline seguinte baseada no horário da chamada. O sender incrementa o ordinal somente quando `send_nowait` tem sucesso; por isso, para simular perda de transporte após envio, chamar o driver, então retirar a cópia loopback da fila do hub antes de `handle_msg1`. `retry_base_ms` capturado após os três envios faz todos os primeiros deadlines vencerem em T1; chamadas dirigidas a A/B/C nos T1–T4 evitam catch-up em rajada. Revisão estática, sem fixture executada. [P407](A00-P407-FIPS-V053-FMP-RETRY-DRIVER-TIMING-RECHECK-2026-12-15.md).

### Addendum P384 — overflow terminal de nonce TX em P292-FIP-03

A busca da árvore `src` completa no pin v0.5.3 confirma guards separados em `CipherState::advance_nonce` (cifra inline) e `NoiseSession::take_send_counter` (reserva para worker). Os testes `u64::MAX` da ReplayWindow exercitam recepção, enquanto `test_cipher_state_nonce_sequence` verifica apenas 0→1→2; a fixture MMP reserva mil counters ordinários. A futura regressão deve semear cada rota em `u64::MAX - 1`, confirmar a última reserva/cifra válida, exigir `NonceOverflow` na chamada seguinte e verificar que o estado não faz wrap. P385 localiza o teste Noise sem setter de produção; P386 define fixture Node/UDP e setter restrito a testes para verificar `SendFailed` antes de dispatch. O caso FSP/FMP é separado, pois o counter FSP avança antes da reserva FMP falhar. Nenhum teste executado. [P384](A00-P384-FIPS-V053-SEND-NONCE-OVERFLOW-COVERAGE-RECHECK-2026-12-14.md) · [P385](A00-P385-FIPS-V053-NONCE-TEST-SEAM-PLACEMENT-REVIEW-2026-12-14.md) · [P386](A00-P386-FIPS-V053-NODE-TX-NONCE-OVERFLOW-INTEGRATION-DESIGN-2026-12-14.md).

### Addendum P387 — caminho de acesso à sessão na fixture Node

P387 confirma que `get_peer_mut` e `noise_session_mut` fornecem a sessão Noise promovida usada pelo envio integrado. Não é necessário adicionar accessors a Node ou ActivePeer; o setter `cfg(test)` pode permanecer em `NoiseSession`. [P387](A00-P387-FIPS-V053-NODE-TEST-SESSION-ACCESS-RECHECK-2026-12-14.md).

### Addendum P388 — fixture para counter autenticado e cutover

Para a parte de rekey/drain do P292-FIP-04, P388 mapeia `rekey_parity::linked_pair`, `rekey_to_pending` e `cutover`. Semear o TX do sender em `H = L + REPLAY_WINDOW_SIZE` permite testar ciphertext inválido em H sem avanço, H autenticado, replay do frame L antes/depois do cutover e aceitação de counter baixo na sessão nova. O frame antigo deve ser processado durante o drain e manter o highest da sessão anterior separado do highest atual. A reconexão após restart continua uma sequência distinta; nenhum teste executado. [P388](A00-P388-FIPS-V053-AUTHENTICATED-HIGH-COUNTER-REKEY-FIXTURE-DESIGN-2026-12-14.md).

### Addendum P389 — restart enquanto a sessão antiga drena

P389 adapta `restart_revealed_by_our_rekey`: antes de reiniciar B, A autentica H na sessão recebida de B; B reinicia com mesma identidade e startup epoch novo; depois do cutover, A conserva H em `previous_session`, aceita frame baixo do handshake novo e rejeita novamente o frame L antigo durante o drain. A rejeição após o restart e a aceitação do frame novo devem ser observadas separadamente. A expiração efetiva do drain continua um caso adicional; sem execução. [P389](A00-P389-FIPS-V053-RESTART-REPLAY-EPOCH-TEST-DESIGN-2026-12-14.md).

### Addendum P390 — counter alto autenticado ao expirar o drain

P390 localiza em `stored_msg2` o caminho já integrado de drain expirado: com 12 s, B recebe a próxima msg1, remove `previous_session` e o índice antigo, responde e adota a sessão seguinte. Estender um caso irmão para autenticar H na sessão de B antes do cutover, observar H em `previous_session`, rejeitar L durante o drain e confirmar que o novo handshake aceita counter baixo depois que o slot antigo expira. A cobertura existente não registra H; desenho sem execução. [P390](A00-P390-FIPS-V053-HIGH-COUNTER-DRAIN-EXPIRY-TEST-DESIGN-2026-12-14.md).

### Addendum P391 — prova de roteamento após expiração e índice reutilizado

`ReceivedPacket` pode ser clonado e entregue diretamente a `handle_encrypted_frame`; índice sem mapeamento retorna antes da decriptação. Ao completar o drain, porém, o responder libera `p0` e logo aloca índice aleatório para a pending. Comparar `pending_our_index()` a `p0` antes de concluir que qualquer mapeamento prova vazamento: se iguais, a sessão antiga saiu e a nova pending reutilizou o número. Separar descarte de índice ausente da falha AEAD na pending; exigir janela pending inalterada no segundo ramo. A possibilidade de colisão é estática e não foi reproduzida. [P391](A00-P391-FIPS-V053-DRAIN-INDEX-REUSE-REPLAY-PROBE-RECHECK-2026-12-14.md).

## Fontes adicionais

### Addendum P379 — P292-FIP-04, isolamento de replay window por época

Acrescentar uma sequência integrada futura para cada pin FIPS avaliado: (1) na época A, tentar primeiro um frame de counter alto H com AEAD inválida e confirmar que a janela não avança; (2) autenticar H, confirmar seu avanço e recusar separadamente um frame atrasado que ficou fora da janela; (3) após rekey controlado, aceitar o primeiro frame legítimo de counter baixo na nova NoiseSession B e testar separadamente a janela A durante drain; (4) depois do drain e após um handshake novo, confirmar que a sessão nova não herda o highest. Registrar IDs de sessão/época, estado antes/depois e motivo de recusa sem material de chave.

Executar release v0.5.3 e master separadamente, usando a janela própria de cada pin. O release já tem um controle integrado separado para frames de counter alto com AEAD inválida; não contar esse caso como prova de alta autenticada seguida de cutover. [P380](A00-P380-FIPS-V053-HIGH-COUNTER-TEST-COVERAGE-RECHECK-2026-12-14.md). Este addendum é critério de validação técnica do candidato, não decisão sobre máximo de avanço, tolerância a reordenação ou política de produto. A sequência ainda não foi executada; gates A00/P35 permanecem pré-condições.

- [P25/P35 — perfil e bancada Linux](A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md).
- [P288 — oito critérios de fechamento P149](A00-P288-P149-BOOTSTRAP-CLOSURE-CRITERIA-2026-12-14.md).
- [P291 — estado consolidado do Gate](A00-P291-GATE-READINESS-REBASELINE-2026-12-14.md).
- [FIPS v0.5.3 replay](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/replay.rs#L33-L83) e [testes](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/tests.rs#L285-L430).
- [Freenet v0.2.177 self-tests de release/update](https://github.com/freenet/freenet-core/tree/725d894a545d5c80abed12f53253413d800f336f/scripts).
- [rust-libp2p v0.57.1 Relay behavior](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/relay/src/behaviour.rs#L50-L80) e [testes](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/relay/tests/lib.rs#L42-L120).

### Addendum P410 — estados distintos chamados pending em `P292-FIP-02`

`pending_count()` pertence ao guard RAII do `HandshakeRateLimiter`: conta handlers Msg1 em voo, incrementa após admissão e volta ao baseline quando `handle_msg1` retorna. A sessão e o `msg2` responder retidos ficam em `ActivePeer` e sobrevivem ao retorno do handler até frame autenticado/cutover ou expiração do hold. Como o harness P403 processa cada pacote com `await` serial, `PendingLimit=0` no traço P399 é esperado e não prova saturação concorrente. Coletar separadamente (a) deltas de decisão em `start_handshake`, (b) baseline do slot após cada handler e witness dentro do handler, e (c) presença da pending de A e igualdade byte a byte do `msg2` T0/T3. Configurar e registrar `max_pending_inbound=1000` (default do pin); caso concorrente é cobertura separada. Evidência estática, sem implementação ou execução; `P292-FIP-02` permanece pendente. [P410](A00-P410-FIPS-V053-FMP-LIMITER-VS-PROTOCOL-PENDING-2026-12-15.md).

### Addendum P411 — acesso existente para observar a pending responder

A fixture interna não precisa de novo accessor: `Node.get_peer` retorna `ActivePeer`; `pending_new_session`, `pending_our_index` e `pending_their_index` são públicos. `pending_role` e `RekeyRole` são crate-private e podem ser usados por teste dentro da crate. Em T0 e T3, registrar papel `Responder`, presença da sessão e os mesmos índices; combinar com igualdade byte a byte do `msg2` e, após frame autenticado, verificar cutover/limpeza. Isso observa a pending de protocolo, enquanto `pending_count()` continua restrito ao slot do limiter (P410). Evidência estática; nenhuma fixture executada. [P411](A00-P411-FIPS-V053-FMP-PENDING-OBSERVER-ACCESS-2026-12-15.md).

### Addendum P412 — witnesses de dados/heartbeat após cutover no P292-FIP-02

Após a recuperação/cutover de cada spoke, capturar índices atuais e confirmar pending limpa; em seguida enviar IPv6 distinto nos dois sentidos via `handle_tun_outbound` e exigir payload exato em cada TUN receiver. Para heartbeat, capturar `packets_recv` por endpoint, enviar um frame `Heartbeat` autenticado em cada sentido e, após entrega, exigir delta +1 no receptor e zero decrypt failures. `packets_recv` é atualizado após `AEAD`; o helper existente `rekey_parity::heartbeat` pode ser reaproveitado dentro dos testes da crate. `Heartbeat` enviado sem recepção, ou tráfego reverso sozinho, não substitui os índices/pending/cutover e o fluxo de dados, nem prova o scheduler periódico ou WAN liveness. Evidência estática; fixture multi-peer segue pendente. [P412](A00-P412-FIPS-V053-FMP-POST-CUTOVER-TRAFFIC-OBSERVABILITY-2026-12-15.md).

### Addendum P413 — preparar FSP antes dos witnesses de dados em P292-FIP-02

A convergência `run_tree_test_with_configs` estabelece apenas peers FMP; para cada aresta H–A/B/C, popular o cache de coordenadas e chamar `Node::initiate_session` do hub ao spoke, processando frames manualmente até ambos reportarem FSP established. Instalar sinks TUN e validar payload baseline exato em ambos os sentidos antes do cenário. Só depois backdate por 31 s os ActivePeer de ambos os lados de cada aresta, preservando os gates P401; reancorar o clock FMP e capturar o baseline do observador após todo setup. Os frames de sessão/dados passam pelo dispatch `PHASE_ESTABLISHED`, portanto não entram no observador de decisões `PHASE_MSG1`. Depois de cada cutover, aplicar os witnesses P412. Evidência estática, sem fixture executada. [P413](A00-P413-FIPS-V053-FMP-FSP-SESSION-SETUP-ORDER-2026-12-15.md).

### Addendum P414 — fases externas FMP versus internas FSP

Precisão de camada para P413: “`PHASE_ESTABLISHED`, não `PHASE_MSG1`” refere-se às fases externas FMP. O handshake de sessão continua tendo fases `FSP_PHASE_MSG1/2/3`; `initiate_session` leva `SessionSetup` em um `SessionDatagram`, enviado cifrado pelo enlace FMP estabelecido. No recebimento, o dispatcher FMP entrega o frame a `handle_encrypted_frame`, e o parser FSP encaminha sua fase interna ao handler correspondente. Por isso, preparar FSP segue obrigatório para os dados P412, enquanto essas mensagens não acionam o observador de novas mensagens `PHASE_MSG1` externas em `handle_msg1`. Capturar baseline depois do setup. Revisão estática, sem fixture/teste/build; P292-FIP-02, Gate A00 e P35 continuam pendentes. [P414](A00-P414-FIPS-V053-FMP-OUTER-VS-INNER-FSP-PHASES-2026-12-15.md).

## Adendo P449 — toolchain proposta para rust-libp2p

P449 propõe Rust 1.93.1 para o perfil Linux x86_64 de rust-libp2p, com base no CI do pin e na leitura das declarações rust-version. A mídia privada inclui o instalador verificado. A compatibilidade do perfil e a resolução offline continuam pendentes de ensaio autorizado. [Evidência P449](A00-P449-RUST-LIBP2P-TOOLCHAIN-SELECTION-2026-12-15.md).
