# A00 P349 — crosswalk source/archive dos build scripts rust-libp2p

Data: 14/12/2026. **Reconciliação documental e leitura estática; nenhum build script, candidato ou teste foi executado.**

## Objetivo, escopo e critério

- **Objetivo:** confirmar a proveniência de todos os entrypoints de build de dependências do perfil rust-libp2p fixado para P35.
- **Escopo:** commit raiz 2fed78f074af91e0c7440eedd08b8f898ad4a3fe; perfil P218 Linux x86_64, sem defaults, com noise e quic; os 195 archives registry de P219; os 10 pacotes locais do workspace; comparação por arquivo P233 e os dois scripts Serde conferidos em P345.
- **Critério:** identificar os entrypoints nos manifests e ligá-los aos pins/source paths de P231. O crosswalk de scripts foi fechado. Isso não equivale à identidade de cada crate, à ausência de efeitos dinâmicos nem ao aceite do laboratório P35.

## Inventário e crosswalk

P219 relaciona 205 componentes registrados além do pacote raiz: 195 archives registry e 10 crates locais. Os 195 arquivos .crate disponíveis no cache foram rehashados contra P219; todos coincidem. Os manifests Cargo foram lidos diretamente dos archives sem extração para o checkout. Para cada pacote, foi respeitado package.build quando definido; caso contrário, foi verificada a descoberta convencional build.rs.

O pacote raiz libp2p e os dez crates locais estão no commit 2fed78f074af91e0c7440eedd08b8f898ad4a3fe. Seus manifests não definem package.build e os caminhos build.rs convencionais não existem. Assim, não acrescentam entrypoints ao inventário.

| Pacote local no pin do workspace | Diretório de fonte |
| --- | --- |
| libp2p 0.57.1 (raiz) | . |
| libp2p-allow-block-list 0.7.0 | misc/allow-block-list |
| libp2p-connection-limits 0.7.0 | misc/connection-limits |
| libp2p-core 0.44.0 | core |
| libp2p-identity 0.3.0 | identity |
| libp2p-noise 0.47.0 | transports/noise |
| libp2p-quic 0.14.0 | transports/quic |
| libp2p-swarm 0.48.0 | swarm |
| libp2p-tls 0.7.0 | transports/tls |
| multistream-select 0.14.0 | misc/multistream-select |
| rw-stream-sink 0.5.0 | misc/rw-stream-sink |

Foram encontrados 28 entrypoints ativos entre as dependências registry. P233 contém 26 comparações por arquivo; P345 cobre os dois build.rs Serde que faltaram no índice P233:

| Crate | Entrypoint no archive | Resultado do arquivo |
| --- | --- | --- |
| anyhow 1.0.104 | build.rs | P233 byte a byte |
| aws-lc-rs 1.18.1 | build.rs | P233 byte a byte |
| aws-lc-sys 0.45.0 | builder/main.rs | P233 byte a byte |
| curve25519-dalek 5.0.0 | build.rs | P233 byte a byte |
| generic-array 0.14.7 | build.rs | P233 igual após normalização LF/CRLF |
| getrandom 0.3.4 | build.rs | P233 byte a byte |
| getrandom 0.4.3 | build.rs | P233 byte a byte |
| icu_normalizer_data 2.2.0 | build.rs | P233 byte a byte |
| icu_properties_data 2.2.0 | build.rs | P233 byte a byte |
| libc 0.2.190 | build.rs | P233 byte a byte |
| libm 0.2.16 | build.rs | P233 byte a byte |
| nix 0.30.1 | build.rs | P233 byte a byte |
| num-traits 0.2.19 | build.rs | P233 byte a byte |
| oid-registry 0.8.1 | build.rs | P233 byte a byte |
| parking_lot_core 0.9.12 | build.rs | P233 byte a byte |
| paste 1.0.15 | build.rs | P233 byte a byte |
| portable-atomic 1.14.0 | build.rs | P233 byte a byte |
| proc-macro2 1.0.107 | build.rs | P233 byte a byte |
| quinn-udp 0.5.15 | build.rs | P233 byte a byte |
| quinn 0.11.12 | build.rs | P233 byte a byte |
| quote 1.0.47 | build.rs | P233 byte a byte |
| ring 0.17.14 | build.rs | P233 byte a byte |
| rustls 0.23.45 | build.rs | P233 byte a byte |
| serde 1.0.229 | build.rs | P345 igual após normalização LF |
| serde_core 1.0.229 | build.rs | P345 igual após normalização LF |
| snow 0.10.0 | build.rs | P233 byte a byte |
| thiserror 1.0.69 | build.rs | P233 byte a byte |
| thiserror 2.0.21 | build.rs | P233 byte a byte |

Resultado consolidado: **28/28 entrypoints** correspondem aos respectivos source pins de P231: 25 byte a byte e três após normalização de quebras de linha. Para os 26 arquivos P233, são 25 byte a byte e um normalizado; os dois scripts de P345 também coincidem após LF.

Isso não fecha a comparação dos crates inteiros. Entre os 28 purls, o status agregado de P233 registra 23 crates com todos os arquivos comparáveis iguais, um normalizado, dois com diferença de conteúdo/membros e dois com cargo-package-failed. Para aws-lc-sys, P234 carregou o submódulo pinado aws-lc em 02561621ffa4cf17c0c4f70bc11a82df36b42ae9 e reproduziu o archive; seu build script já coincide byte a byte. Para ring 0.17.14, P235/P242 mantêm 106 arquivos pregenerated/ exclusivos do archive sem recibo que demonstre como foram preparados/publicados. Para serde e serde_core, P233 falhou ao empacotar dependências exatas yanked; P345 fecha apenas a correspondência dos dois build.rs.

## Leitura estática para P35

Uma triagem textual dos 28 scripts não encontrou as assinaturas diretas reqwest, ureq, curl, wget, TcpStream, UdpSocket, download, http::, https:: ou git clone. Doze scripts mencionam Command::new ou process::Command; seis mencionam RUSTC_WRAPPER ou RUSTC_WORKSPACE_WRAPPER. São contagens lexicais: não descrevem por completo caminhos condicionais, ferramentas filhas, wrappers ou comportamento de rede e não provam ausência de egress.

O entrypoint customizado de aws-lc-sys é builder/main.rs. No source pinado, ele tenta selecionar uma instalação de sistema quando permitido; sem uma instalação utilizável, escolhe entre o builder cc e CMake conforme dependências e configuração. P35 deve fixar ou registrar AWS_LC_SYS_USE_SYSTEM, AWS_LC_SYS_SYSTEM_DIR, AWS_LC_SYS_CMAKE_BUILDER e AWS_LC_SYS_NO_PREGENERATED_SRC, além de pkg-config se a detecção de sistema for usada, CC/flags, CMake quando escolhido, PATH e os wrappers Rust. A condição use_prebuilt_nasm exige Windows x86_64; esse ramo não é o alvo Linux x86_64 deste perfil. O perfil também não seleciona bindgen nem fips, conforme P29. Se um override tirar o build do caminho pregenerado, revisar os auxiliares nativos conforme P36.

Para ring, o input consumido é o .crate pinado por P219; a distribuição contém assembly pregenerado para o alvo Linux x86_64 e ainda compila C. A reprodução integral desses membros a partir do commit limpo continua separada da utilização do archive cujo checksum está fixado. P35 deve registrar o archive usado e manter explícita essa distinção.

## Limites e decisão

A leitura fecha apenas a correspondência dos entrypoints. A busca lexical não é prova de build offline; o source/archive completo continua sem fechamento para ring, e o caminho efetivo de AWS-LC depende do ambiente. Nenhum build, teste, script de candidato, instalação, benchmark ou tráfego foi executado. P35 continua sem aceite por falta de prova de laboratório isolado e egress bloqueado; Gate A00 permanece PENDENTE. Não houve alteração de código, dependências, snapshots, ADRs ou arquitetura.

## Fontes

- [P218 — SBOM rust-libp2p Linux](sbom/A00-P218-RUST-LIBP2P-V0.57.1-LINUX-NO-DEFAULT-NOISE-QUIC.cdx.json)
- [P219 — checksums dos archives](sbom/A00-P219-REGISTRY-ARCHIVE-CHECKSUMS-2026-12-13.csv)
- [P231 — pins e caminhos de source](sbom/A00-P231-CARGO-ARCHIVE-SOURCE-PINS-2026-12-13.csv)
- [P233 — comparação de conteúdo](A00-P233-CARGO-UPSTREAM-CONTENT-COMPARISON-2026-12-13.md) e [comparação por arquivo](sbom/A00-P233-CARGO-UPSTREAM-CONTENT-FILES-2026-12-13.csv)
- [P234 — reconciliação dos submódulos](A00-P234-SUBMODULE-CARGO-ARCHIVE-RECONCILIATION-2026-12-13.md)
- [P235 — membros residuais](A00-P235-RESIDUAL-CARGO-ARCHIVE-MEMBERSHIP-2026-12-13.md) · [P242 — publicação de ring](A00-P242-RING-0.17.14-PUBLICATION-PATH-2026-12-13.md) · [P348 — rebaseline ring](A00-P348-FREENET-NATIVE-ARCHIVE-FOLLOWUP-2026-12-14.md)
- [P345 — scripts Serde](A00-P345-SERDE-BUILD-SCRIPT-PIN-COMPARISON-2026-12-14.md)
- [P29 — toolchains nativos](A00-P29-NATIVE-BUILD-TOOLCHAINS-2026-12-11.md) · [P34 — subprocessos](A00-P34-BUILD-SUBPROCESS-INVENTORY-2026-12-11.md) · [P36 — auxiliares nativos](A00-P36-NATIVE-HELPER-SOURCE-REVIEW-2026-12-11.md)
- [P292 — plano comparativo](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md) · [matriz P35](A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md)
