# A00 P35 — matriz host/alvo e plano de bancada

Data: 11/12/2026.

## Plano de VMs privadas — P427, 15/12/2026

P427 propõe duas VMs Linux x86_64 com switch Hyper-V privado, mídia somente leitura e critérios de aceite. O orçamento inicial excede a memória livre observada; a disponibilidade de Hyper-V e a autorização de preparação devem ser confirmadas antes de criar objetos. O plano não aceita P35 nem cobre ARM32 por si só. [P427](A00-P427-P35-PRIVATE-HYPERV-LAB-PROPOSAL-2026-12-15.md).

## Alternativas de virtualização — P426, 15/12/2026

O inventário read-only não encontrou comandos Hyper-V/VirtualBox/VMware/QEMU/Multipass nem o executável Windows Sandbox; apenas Docker Desktop apareceu entre os produtos pesquisados. WSL contém somente `docker-desktop`, e P424 constata que o daemon está compartilhado e o egress não provado. P35 continua sem aceite; não alterei o host nem iniciei VM/candidato. [P426](A00-P426-P35-ALTERNATE-LOCAL-LAB-INVENTORY-2026-12-15.md) · [P424](A00-P424-P35-DOCKER-DESKTOP-CURRENT-STATE-RECHECK-2026-12-15.md).

## Estado atual do host — P424, 15/12/2026

O recheck read-only encontra somente WSL `docker-desktop` e o contexto Docker `desktop-linux`, já com contêineres ativos de outros projetos. Os perfis Windows Firewall têm padrão de saída `Allow` e logging desligado. Não há prova de egress bloqueado nem daemon dedicado e descartável; P35 segue não aceito. Nenhuma alteração, build ou execução ocorreu. [P424](A00-P424-P35-DOCKER-DESKTOP-CURRENT-STATE-RECHECK-2026-12-15.md).

## Crosswalk source/archive dos build scripts Freenet — P347, 14/12/2026

P347 fecha 55/55 entrypoints de dependências do Freenet `.177`: 51 em P233 (49 byte a byte, dois normalizados) e quatro fora do índice (object/redb exatos; serde/serde_core normalizados). O `build.rs` raiz consulta Git e admite overrides para hash, estado dirty e versão mínima compatível; `SOURCE_DATE_EPOCH` controla o timestamp e, ausente, usa o relógio atual. Registre/fixe esses valores, wrappers e `ISLE_SOURCE_DIR`; mantenha `FREENET_REGEN_FLATBUFFERS` ausente no padrão e controle `JEMALLOC_*`. P234 resolve as diferenças submodule de lzma, jemalloc e zstd; P235/P242 deixam a origem dos 106 arquivos `pregenerated/` de `ring` sem prova. Ver [P347](A00-P347-FREENET-BUILD-SCRIPT-SOURCE-CROSSWALK-2026-12-14.md) e [P348](A00-P348-FREENET-NATIVE-ARCHIVE-FOLLOWUP-2026-12-14.md).

## Rebaseline de membros nativos Freenet — P348, 14/12/2026

P234 reproduz integralmente os archives de `lzma-sys`, `tikv-jemalloc-sys` e `zstd-sys` após carregar seus submódulos fixados. `ring@0.17.14` conserva 106 membros `pregenerated/` sem reprodução no commit limpo; P242 encontra a rotina `RING_PREGENERATE_ASM=1` e cronologia compatível, mas não um recibo da publicação. P35 deve guardar o checksum exato do `.crate` e declarar se exige também reprodução source/archive completa. [P348](A00-P348-FREENET-NATIVE-ARCHIVE-FOLLOWUP-2026-12-14.md).

## Crosswalk source/archive dos build scripts rust-libp2p — P349, 14/12/2026

P349 confirma 28/28 entrypoints no perfil Linux rust-libp2p noise+quic: 25 byte a byte e três após normalização de quebras de linha. Os 195 archives registry coincidem com P219; root e 10 crates locais não adicionam scripts. A busca lexical encontra zero assinaturas diretas de rede, 12 scripts com APIs de processo e seis com wrappers Rust, sem provar egress. Para P35, registrar os wrappers e controlar a escolha AWS-LC entre instalação de sistema, cc e CMake; fixar/registrar AWS_LC_SYS_USE_SYSTEM, AWS_LC_SYS_SYSTEM_DIR, AWS_LC_SYS_CMAKE_BUILDER, AWS_LC_SYS_NO_PREGENERATED_SRC, pkg-config se utilizado, CC/flags e ferramentas escolhidas. NASM pré-montado é condicionado a Windows x86_64 e não corresponde ao alvo deste perfil. A comparação integral de ring mantém 106 membros pregenerated/ sem recibo; guardar o checksum P219 e tratar reprodução completa como critério separado. P35 e Gate A00 seguem pendentes. Ver [P349](A00-P349-RUST-LIBP2P-BUILD-SCRIPT-SOURCE-CROSSWALK-2026-12-14.md), [P234](A00-P234-SUBMODULE-CARGO-ARCHIVE-RECONCILIATION-2026-12-13.md), [P348](A00-P348-FREENET-NATIVE-ARCHIVE-FOLLOWUP-2026-12-14.md) e [P36](A00-P36-NATIVE-HELPER-SOURCE-REVIEW-2026-12-11.md).

## Pin e escopo do interop rust-libp2p — P350, 14/12/2026

Os logs P300 resolvem o action externo @master para o commit f5a4177001670e956befacc63c3fc97ab8d0a44e nesta execução histórica. P350 reconstrói 216 specs nativos potenciais, mas os jobs falharam ao montar as imagens com edition 2024 e os passos de teste foram pulados. Para qualquer repetição, fixar o SHA da action, versão Node (a action usa lts/*), lock npm, JSON de capabilities, imagem e versão Cargo; guardar pares gerados/resultados por transporte. A matriz esperada não é resultado de CI e não aceita P35. Ver [P350](A00-P350-RUST-LIBP2P-INTEROP-ACTION-PIN-RECONCILIATION-2026-12-14.md) e [P300](A00-P300-RUST-LIBP2P-NOISE-QUIC-INTEROP-COVERAGE-2026-12-14.md).

## Crosswalk source/archive dos build scripts — P346, 14/12/2026

P346 confirma correspondência dos 43 entrypoints de build FIPS com os respectivos pins: 39 byte a byte e quatro após normalização LF/CRLF. As diferenças agregadas em outros membros de crates e P35 continuam pendentes; ver P346.

## Source pin de build scripts serde — P345, 14/12/2026

P345 compara os dois `build.rs` de `serde`/`serde_core` ao commit pinado e encontra texto idêntico após normalização LF. Os demais arquivos dos crates continuam sem comparação upstream completa por causa dos erros `cargo package` de P233. P35 segue pendente; ver P345.

## Entry points de build FIPS — P344, 14/12/2026

P344 encontra 43 scripts de build de dependências no grafo normal/build FIPS; todos os archives locais coincidem com P219. A comparação integral dos crates `serde`/`serde_core` segue pendente em P233; P345 compara seus `build.rs`. A busca não acha assinatura direta de rede, mas encontra referências a APIs de subprocesso e wrappers; registrar `RUSTC_WRAPPER`/toolchain no futuro recibo P35. Ver P344–P346.

## Inventário de isolamento local — P343, 14/12/2026

Hypervisor está presente, mas o WSL lista somente `docker-desktop`; o módulo Hyper-V não está disponível e consultar os recursos Windows requer elevação. Não foi possível identificar outra VM ou sandbox aceitável. P35 segue sem aceite; ver P343.

## Auditoria WFP do host — P342, 14/12/2026

`auditpol /get` não foi autorizado pela sessão (`0x00000522`); a consulta dos eventos Security 5156/5157 dos três dias anteriores não encontrou registros. Isso não determina o estado da auditoria nem associa o push a um fluxo. P35 segue não aceito; ver P342.

## Regra Windows e logging — P341, 14/12/2026

P341 encontra regra de saída `Block` para qualquer programa e endereço externo, com status `Enforced`, mas o push GitHub teve sucesso e logs de fluxo estão desligados. Sem correlacionar o tráfego observado ao processo/caminho e à regra, não há evidência suficiente para aceitar Docker/WSL como ambiente P35 sem egress. Não foi feita sonda nem alteração; ver P341.

## Hyper-V Firewall WSL — P340, 14/12/2026

O creator ID WSL ativo foi identificado no `ActiveStore`; Hyper-V Firewall está habilitado, mas a saída padrão é `Allow` nos perfis Domain, Private e Public. As regras default de saída também permitem qualquer protocolo/endereço/porta; nenhuma regra de saída `Block` apareceu para WSL. Assim, esta camada não aceita o Docker Desktop como ambiente sem egress. A política efetiva de processo/backend continua sem comprovação e nenhuma regra foi alterada. [P340](A00-P340-P35-WSL-HYPERV-EGRESS-CHECK-2026-12-14.md).

## Rebaseline de pins — P307, 14/12/2026

A tabela abaixo preserva P25 como fotografia histórica: o SBOM Freenet foi coletado em `v0.2.176` e no host Windows→Linux. Para a primeira execução futura, usar os pins P292: FIPS `v0.5.3`, Freenet `v0.2.177` (`725d894a545d5c80abed12f53253413d800f336f`) e rust-libp2p `v0.57.1`. P217 fornece o perfil Freenet nativo Linux. Entre `.176` e `.177`, os triples dos workflows/toolchain consultados coincidem, mas os arquivos mudaram; revisar comandos e scripts no pin `.177`. [P307](A00-P307-P35-CURRENT-PIN-REBASELINE-2026-12-14.md) · [Plano P292](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md).

## Pré-requisitos de build FIPS — P310, 14/12/2026

No FIPS .5.3, default=[] não elimina BlueZ: o alvo Linux GNU ativa bluer → DBus/libdbus-sys/pkg-config; a CI instala libdbus-1-dev. build.rs chama Git para embutir commit e estado, então .git deve ser preservado. ci-local.sh --build-only também executa sudo nft -c e não fixa Cargo em offline/locked. O comando proposto para rodada futura é CARGO_NET_OFFLINE=true cargo build --release --bins --examples --frozen; preparar cache de dependências normais e dev exigidas pelos exemplos, além de Rust 1.94.1, DBus/pkg-config, toolchain nativa e Git. Nenhum build/script foi executado; P35 segue sem host aceito. [P310](A00-P310-FIPS-NATIVE-BUILD-ENTRYPOINT-P35-REVIEW-2026-12-14.md).

## Dependências dos scripts transitivos — P311, 14/12/2026

P218 alcança rustables → bindgen → clang-sys: são necessários headers UAPI Linux e libclang compartilhada detectável. ring e secp256k1-sys compilam C via cc; no archive registry do ring, Linux x86_64 usa assembly pré-gerados e não precisa de Perl/NASM. Adicionar ao preparo P35 compilador/linker, libclang e headers; nome dos pacotes depende da distribuição escolhida. Leitura parcial, sem execução; host continua não aceito. [P311](A00-P311-FIPS-NATIVE-BUILD-DEPENDENCY-SCRIPTS-2026-12-14.md).

## Proveniência da FFI gerada — P312, 14/12/2026

A geração rustables/bindgen usa headers UAPI Linux e libclang do host; ambos ficam fora do Cargo.lock. Para comparar a saída P35, registrar versão/hash dos headers, caminho/versão/hash da libclang, BINDGEN_EXTRA_CLANG_ARGS e SHA-256 do sys.rs em OUT_DIR. Nenhuma saída foi gerada nesta rodada; matriz N/D e host não aceito. [P312](A00-P312-RUSTABLES-BINDGEN-INPUT-PINNING-2026-12-14.md).

## Cobertura dos perfis SBOM — P313, 14/12/2026

P217/P218 correspondem aos três pins, conjuntos de features e perfil normal/build x86_64, mas excluem dev-dependencies. O comando P310 compila exemplos e as suites P292 compilam testes; o cache P35 precisa incluir esses grafos suplementares. O teste FIPS de runtime com usize 32 exige alvo e catálogo próprios. Nenhum perfil dev/32-bit foi produzido. [P313](A00-P313-SBOM-TEST-PROFILE-COVERAGE-2026-12-14.md).

## Perfis dev e limite do gerador — P314, 14/12/2026

O cache FIPS deve cobrir dev-dependencies do Nextest e dos exemplos, feature `profiling` e runtime 32-bit; a CI também executa um teste de biblioteca em release. Freenet executa Nextest no workspace com features próprias; o SBOM P217 cobre somente `freenet` com defaults. rust-libp2p precisa manter `noise,quic`, Relay e CI `all-features` separados. O gerador local fixa arestas `normal,build`, aceita uma raiz e não cobre o workspace completo em uma saída. Nenhum grafo dev foi produzido; perfis e cache P35 seguem pendentes. [P314](A00-P314-P35-DEV-SBOM-GENERATOR-COVERAGE-2026-12-14.md).

## Desenho de coleta workspace/dev — P315, 14/12/2026

P315 aponta metadata Cargo como fonte de IDs/edge kinds/features e `cargo tree` como fonte de seleção `--workspace`, `--exclude`, alvo e features. O método mantém a seleção do teste, emite BOM por pacote raiz e preserva kind por aresta num sidecar, sem criar aresta artificial entre membros. O atlas atual exige três perfis, então o corpus workspace precisa de entrada separada. Compatibilidade, colisões de identidade e cobertura ainda precisam ser validadas; nenhum grafo foi coletado. [P315](A00-P315-CARGO-METADATA-WORKSPACE-DEV-GRAPH-DESIGN-2026-12-14.md).

## Features resolvidas e seleção exata — P318, 14/12/2026

O gerador atual não repassa features/alvo a metadata, imprime só `{p}` no tree e não registra features ativas por dependência no CycloneDX. A nova proveniência deve conter flags pedidos e features resolvidas por Package ID, junto a seleção roots/exclusions e edges tipadas; metadata sem `--exclude` não pode ser tratada como grafo da suite. `cargo tree` continua aproximação do grafo de `cargo test`, não prova exata das unidades compiladas. Compatibilidade com Cargo 1.94.1/1.95.0 e sidecar ainda precisam ser especificados/testados; nenhum código, teste ou grafo de candidato foi produzido. [P318](A00-P318-SBOM-WORKSPACE-FEATURE-PROVENANCE-GAP-2026-12-14.md).

## Rechecagem por kind nos Cargos dos pins — P319, 14/12/2026

No FIPS `v0.5.3` com Cargo 1.94.1, `normal,build,dev` produziu 326 chaves `name@version`; unir `normal,build` e `dev` deu 306, com 20 ausentes e cinco divergências de features. No Freenet `.177` com Cargo 1.95.0 e `--workspace --exclude freenet-ping-types`, a árvore combinada tem 537; a união separada, 485, com 52 ausentes e 15 divergências. Começar pela árvore conjunta preserva melhor closure/unificação, mas metadata ainda não foi reconciliado para kinds/targets no Freenet. As consultas foram Windows host→Linux alvo; não provam host Linux nativo. Nenhum build/teste; host P35, cache e Gate A00 continuam sem aceite. [P319](A00-P319-CARGO-TREE-EDGE-KIND-UNION-RECHECK-2026-12-14.md).

## Reconciliação metadata/tree — P320, 14/12/2026

No Freenet .177, Cargo 1.95.0 e seleção P292, a comparação da árvore combinada contra metadata host Windows + alvo Linux encontrou todas as 1.690 arestas par+kind; nenhuma colisão ou aresta sem correspondência. Seis são somente host, 70 somente Linux e 1.614 comuns. Isso reduz a lacuna de mapeamento, mas 31 pares selecionados ainda têm declarações metadata múltiplas e 16 grupos par+kind da árvore têm condições `target` distintas (23 no metadata host+Linux inteiro). A matriz P35 continua sem host aceito: falta a repetição nativa Linux e avaliar quais condições target estão ativas no perfil para excluir as demais do sidecar. Sem build/teste ou grafo gerado para o Ideal Mesh. [P320](A00-P320-CARGO-TREE-METADATA-EDGE-KIND-RECONCILIATION-2026-12-14.md).

## Cargo host=alvo Linux em container — P321, 14/12/2026

A seleção Freenet P292 foi repetida em container Linux x86_64/Rust 1.95.0 sob Docker Desktop/WSL2, com rede desativada e checkout/cache read-only. Metadata `host-tuple` e alvo Linux foram byte-identical, e as 1.686 arestas tipadas do tree tiveram match. Comparada à árvore Windows→Linux, houve 6 arestas/3 nós só no Windows e 2 arestas de build só no Linux; os 534 nós comuns mantiveram features. Serve como evidência isolada host=alvo; não aceita o host P35 físico/VM, não executa Nextest e não fecha os predicates `target`. [P321](A00-P321-CARGO-LINUX-CONTAINER-HOST-TARGET-RECONCILIATION-2026-12-14.md).

## Avaliação de cfg Linux — P322, 14/12/2026

P322 avaliou os predicates `target` contra `rustc --print cfg` do triple Linux x86_64 GNU, sem `.cargo/config`, `RUSTFLAGS` ou `CARGO_ENCODED_RUSTFLAGS`. Todos os 1.686 pares+kind do tree têm condição ativa; 14 de 16 grupos múltiplos têm um predicate ativo. Dois edges `serde_with` conservam wildcard + `cfg(any(unix, windows))` simultâneos. Isso reduz a ambiguidade do sidecar P292/Linux, mas exige regra para sobreposição e não aceita o container WSL2 como host P35. [P322](A00-P322-CARGO-TARGET-CFG-PREDICATE-RESOLUTION-2026-12-14.md).

## Ferramenta Nextest fora do lockfile — P316, 14/12/2026

FIPS fixa o SHA da action de instalação, mas não versão/hash do executável Nextest; Freenet usa a tag `@v2` sem versão explícita do binário. Os dois perfis `.config/nextest.toml` mudam retries, timeout e serialização. Para P35 offline, pré-posicionar Nextest por release e SHA-256 e guardar hash da configuração, do comando/filtros e, em FIPS, do checker de flaky. Nenhuma suite foi executada; host/cache P35 seguem sem aceite. [P316](A00-P316-NEXTEST-TOOL-PIN-REPRODUCIBILITY-2026-12-14.md).

## Versões vistas nos logs de CI — P317, 14/12/2026

O job FIPS consultado instalou `cargo-nextest 0.9.143`, archive SHA-256 `66786b9abe23920d022a182d1416b1bbc8130dd4872a9553d76985a1708dcd1e`; o job Freenet instalou `0.9.152`, hash `d039b43c3e0958441b6ad0a39c8884d018b3d2e8fb9928f209074b1100b5e17a`. Ambos os workflows continuam usando `latest`. A versão FIPS antecede a correção de 0.9.150 para portable recordings com `--rerun`, que não é usado pelos comandos P292. O recibo P35 deve separar referência histórica da versão efetivamente escolhida; cache/host continuam sem aceite e nenhuma suite foi executada. [P317](A00-P317-NEXTEST-HISTORICAL-CI-VERSIONS-2026-12-14.md).

## Egress do host Windows — P309, 14/12/2026

Os três perfis Windows estão habilitados com saída padrão `Allow`; também existem três regras `codex_sandbox_offline_block_*`, incluindo uma regra ampla de bloqueio externo. Mesmo assim, o push autorizado ao GitHub concluiu nesta sessão. Sem determinar o caminho/escopo, a política efetiva de saída permanece ambígua; `.wslconfig` não existe e isso não prova o modo de rede WSL. Host não aceito, nenhuma regra alterada, nenhum candidato iniciado. [P309](A00-P309-P35-WINDOWS-FIREWALL-EGRESS-REVIEW-2026-12-14.md) · [P308](A00-P308-FREENET-GATEWAY-FLOOR-CI-DELTA-2026-12-14.md).

## Delta de workflows Freenet — P308, 14/12/2026

A revisão completa encontrou mudança também em `mixed-version.yml`, que não constava no escopo inicial P307. A CI `.177` chama o self-test sintético `gateway_joins_below_floor_test.sh` e inclui helper/teste no ShellCheck; a opção `--reporter` não autentica o endereço declarado no log. O workflow mixed-version adiciona logs `info` de transport/connect/network bridge e executa cenários que baixam releases/imagens e usam Docker NAT; fica fora da bancada P35 offline. O canário de autoatualização amplia o timeout de 35 para 45 minutos. Targets continuam iguais e `rust-toolchain.toml` não mudou. [P308](A00-P308-FREENET-GATEWAY-FLOOR-CI-DELTA-2026-12-14.md) · [P307](A00-P307-P35-CURRENT-PIN-REBASELINE-2026-12-14.md).

## Rechecagem da opção Docker — P306, 14/12/2026

A documentação oficial do Docker descreve `--network none` como namespace isolado com loopback; a rede normal do Docker Desktop usa o backend no host para conexões externas. Isso oferece uma opção de contenção para avaliação futura, mas não substitui digest de imagem, cache pré-carregado, mounts controlados, ausência de credenciais/socket e política de egress host/VM. O host atual não foi aceito como laboratório: a política efetiva de egress do host não foi validada e nenhuma regra foi alterada; nenhum contêiner/candidato foi iniciado. [P306](A00-P306-P35-DOCKER-DESKTOP-ISOLATION-REVIEW-2026-12-14.md) · [Docker `none`](https://docs.docker.com/engine/network/drivers/none/) · [Rede Docker Desktop](https://docs.docker.com/desktop/features/networking/).

## Objetivo e estado

Converter as matrizes declaradas pelos três candidatos e os achados P29–P34 em uma proposta reproduzível de bancada isolada. Escopo documental: nenhum build, script, teste ou candidato foi executado. A primeira rodada futura cobre Linux x86_64 nativo com os pins P292; P25 permanece como inventário histórico, e os alvos adicionais continuam separados por projeto e não são evidência de compatibilidade.

## Matriz histórica derivada de P25 e dos workflows fixados

| Candidato / perfil histórico P25 | Host → alvo no P25 | Alvos adicionais declarados nas fontes históricas fixadas | Leitura para a bancada |
|---|---|---|---|
| FIPS `v0.5.3`, defaults | Linux x86_64 → `x86_64-unknown-linux-gnu` | CI nativo em Linux x86_64, Linux ARM64, macOS e Windows; pacote macOS para `aarch64-apple-darwin` e `x86_64-apple-darwin`; Android via Linux com `aarch64-linux-android` e `armv7-linux-androideabi`; OpenWrt musl para `aarch64-unknown-linux-musl` e `x86_64-unknown-linux-musl`. | Primeiro perfil P25. A CI principal usa build nativo no runner Windows sem declarar um `--target`; não assumir uma tripla além da que o runner/toolchain efetivamente fornece. Android e OpenWrt exigem SDK/toolchain por alvo. |
| Freenet `v0.2.176`, defaults (pin P25 histórico) | Linux x86_64 → `x86_64-unknown-linux-gnu` | Linux musl `x86_64-unknown-linux-musl` em `ubuntu-24.04`; `aarch64-unknown-linux-musl` em runner ARM64; `aarch64-apple-darwin` nativo ARM64 e `x86_64-apple-darwin` cross em macOS; `x86_64-pc-windows-msvc`; `wasm32-unknown-unknown` declarado no toolchain. | Perfil P25 histórico. A execução futura usa `v0.2.177` nativo Linux conforme P217 e os workflows daquele pin; não reaproveitar o BOM cruzado nem presumir equivalência de steps. |
| rust-libp2p `v0.57.1`, sem defaults, `noise,quic` | Linux x86_64 → `x86_64-unknown-linux-gnu` | CI declara checks para `wasm32-unknown-unknown`, `wasm32-unknown-emscripten`, `wasm32-wasip1`, `x86_64-apple-darwin` e `x86_64-pc-windows-msvc`. | Primeiro perfil P25, com combinação exata de features. A matriz cross do workflow usa `--all-features`, portanto não valida por si só o perfil P25 `noise,quic`. |

As linhas adicionais representam declarações YAML/manifests nos SHAs P25; não consultamos resultados de jobs nem provamos que executaram ou passaram. Alvos de workflows de release/empacotamento não viram requisitos Ideal Mesh automaticamente. A bancada normativa também pede Linux ARM64 físico, Android em hardware e LAN sem WAN; emulação ou cross-compilação não comprova esses cenários.

## Sequência proposta para um laboratório isolado

1. **Preparação sem executar candidatos:** fixar imagem/VM descartável por digest, SO/arquitetura, commits, toolchains e alvos. Fazer inventário de versões e hashes de `rustc`, Cargo, compiladores C/C++, linker, `pkg-config`, CMake, `make`, shell e toolchains de plataforma necessárias ao perfil. O catálogo de dependências deve estar completo antes de cortar a rede.
2. **Fonte e área gravável:** abrir cópia temporária do commit fixado em diretório descartável; preservar metadados Git locais necessários a scripts de proveniência. Guardar `CARGO_HOME`, `CARGO_TARGET_DIR`, diretório temporário e logs fora do checkout de origem. Depois da execução, comparar o checkout temporário e registrar arquivos criados/modificados, inclusive `Cargo.lock`.
3. **Política de processo e ambiente:** negar saída de rede no nível da VM/container/host; usar `CARGO_NET_OFFLINE=true` para que subprocessos Cargo herdem o modo offline; iniciar a compilação principal com `--frozen` (`--locked` + `--offline`). Para contêiner Docker, avaliar `--network none` e confirmar que não há `host network`, portas publicadas, socket Docker ou mounts graváveis da origem. Isso não substitui o controle do backend/host nem a validação da imagem por digest. Isolar `HOME` e `CARGO_HOME`; não fornecer tokens, chaves ou credenciais. Deixar `RUSTC_WRAPPER`/`RUSTC_WORKSPACE_WRAPPER` vazios salvo ferramenta aprovada, com caminho e hash registrados.
4. **Overrides por perfil:** limpar ou fixar explicitamente `CC`, `CXX`, `AR`, `CMAKE`, `PKG_CONFIG`, `CARGO_TARGET_*_LINKER`, `RUSTFLAGS` e overrides já vistos (`JEMALLOC_OVERRIDE`, `ZSTD_SYS_USE_PKG_CONFIG`, `LZMA_API_STATIC`). Manter `FREENET_REGEN_FLATBUFFERS` ausente no perfil padrão; se a regeneração for necessária, tratá-la como ensaio separado em cópia de trabalho, com `flatc` fixado e diff revisado.
5. **Primeira rodada:** somente `x86_64-unknown-linux-gnu`, com perfil/feature explícitos e dependências previamente presentes no cache isolado. Se faltar crate, índice ou ferramenta, parar e registrar a falta; não permitir que script de candidato baixe ou instale componentes. Abrir novos eixos (ARM64, Windows, macOS, Android, musl ou WASM) apenas após revisar seus subprocessos e preparar toolchain própria.
6. **Recibo e critério de parada:** para cada rodada futura, registrar SHA upstream, hash de `Cargo.lock`, hash do snapshot de arquitetura, imagem do laboratório, versões/hashes de ferramentas, host/alvo/features, configuração de ambiente, log sem segredos, arquivos alterados e resultado. Falta de isolamento de rede, fonte divergente, toolchain não fixada ou modificação inesperada encerra a rodada sem classificar o candidato como construído.

`--frozen` e `--offline` restringem operações Cargo; a negação de rede no nível do sistema é necessária porque processos externos e scripts não Cargo não obedecem a essas flags. O modo offline pode resolver versões diferentes se a fonte não estiver lockada e a cache local variar; preparar a cache e manter `--locked` na invocação principal reduz essa ambiguidade ([opções de `cargo build`](https://doc.rust-lang.org/cargo/commands/cargo-build.html), [configuração `net.offline`](https://doc.rust-lang.org/cargo/reference/config.html#netoffline)).

Não substituir o `cargo metadata` interno de `tun` por `--no-deps` sem análise: o script procura `wintun-bindings` no array `packages`, enquanto a opção oficial `--no-deps` limita a saída aos membros do workspace ([opções de `cargo metadata`](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html)). O isolamento de rede, cache descartável e inspeção de alterações do P33/P34 são a contenção proposta; nenhuma modificação upstream foi feita.

## Addendum P381 — peers Docker sem egress externo (14/12/2026)

P381 diferencia `none` de uma bridge `--internal`: `none` mantém apenas loopback e não interliga peers; a bridge interna permite peer-to-peer e remove a rota externa, mas o gateway pode alcançar serviços do host. Para Docker Desktop Windows, o processo de rede documentado é `com.docker.backend.exe`; a leitura local o encontrou, mas não identificou regra de bloqueio específica com eficácia comprovada. Um ensaio P35 futuro pode usar dois peers nessa bridge, `RUN --network=none` nas etapas de build, imagem/dependências pré-carregadas, sem host network, portas, Docker socket ou mounts graváveis, mais bloqueio de egress no backend. A bridge e o bloqueio não foram configurados nem validados; host continua não aceito. [P381](A00-P381-DOCKER-INTERNAL-NETWORK-P35-CONTAINMENT-REVIEW-2026-12-14.md) · [Registro](../changes/a00-p381-docker-internal-network-p35-containment-review-2026-12-14.md).

## Adendo P456 — alternativa hospedada para revisão

O [experimento sintético P456](A00-P456-HOSTED-CONTAINER-ISOLATION-EXPERIMENT-2026-12-15.md) passou em runner Linux hospedado com dois contêineres, veth exclusivo e controles positivos no host. O resultado permite avaliar essa alternativa na revisão da bancada.

A opção exige revisão do kernel compartilhado, da confiança no runner, da proveniência das entradas e do tratamento de artefatos e logs. A preparação da mídia e o ensaio dos builds offline precisam de plano e autorização. A conectividade externa real permanece sem teste. P35 continua sem aceite e nenhum candidato foi executado.

## Adendo P457 — compilação sintética offline

O [ensaio P457](A00-P457-HOSTED-OFFLINE-BUILD-EXPERIMENT-2026-12-15.md) compilou e testou um fixture com dependência pré-carregada, raiz somente leitura e rede desativada. A mídia real e os candidatos continuam sem execução. O resultado apoia a revisão da alternativa hospedada.

## Adendo P458–P460 — controles públicos e revisão

O [run 49610335368](https://github.com/Coding-BR/ideal-mesh/actions/runs/49610335368) passou nos controles TCP e UDP IPv4. A cobertura de IPv6 público e a confiança no runner continuam pendentes. O [pacote P460](A00-P460-HOSTED-LAB-REVIEW-PACKET-2026-12-15.md) relaciona evidências e decisões necessárias para o aceite.

## Adendo P461 — laboratório dedicado

O titular escolheu definir um laboratório dedicado. O [plano P461](A00-P461-DEDICATED-LAB-PLAN-2026-12-15.md) propõe uma LAN física isolada, metas de capacidade e ensaios por perfil. A infraestrutura ainda precisa ser identificada e verificada. P35, G1 e P408 permanecem pendentes.

## Limites e decisão


Esta matriz não seleciona um candidato, não aprova builds e não cobre os 128 scripts linha a linha. Os perfis P25 são somente Linux x86_64; targets adicionais vêm de workflows estáticos, sem resultados. A opção Docker `--network none` foi delimitada em P306, mas este host ainda não foi validado como laboratório isolado; nenhum passo de execução foi iniciado. Não houve teste, benchmark, score ou mudança arquitetural; gate A00 permanece PENDENTE.
