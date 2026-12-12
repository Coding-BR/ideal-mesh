# Ficha A00 — rust-libp2p

**Estado:** parcial; auditoria, revisão humana e gate A00 pendentes. Nenhuma nota ou decisão de adoção.

## Identificação e escopo

- **Projeto / papel:** [rust-libp2p](https://github.com/libp2p/rust-libp2p), biblioteca modular de transportes, multiplexação, Swarm e protocolos P2P. Papel: baseline de transporte. Não fornece sozinho daemon de malha IP, política de produto ou persistência local.
- **Release / commit auditado:** `v0.57.1`, `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`; revisão datada de 11/12/2026.
- **Mantenedores observados:** Elena Frank e João Oliveira, conforme README no commit fixado. Processo de segurança precisa de confirmação.
- **Toolchain/perfil:** workspace declara Rust `1.88`. P1/P5 usaram perfil representativo `--no-default-features --features noise,quic` em Linux; não é configuração escolhida para o Ideal Mesh.

## Licença e dependências

- A facade `libp2p` declara MIT; P9 encontrou `LICENSE` na raiz do workspace (P8), mas nenhum nome de licença/aviso na lista do pacote Cargo `libp2p 0.57.1`. Confirmar conteúdo e deveres da distribuição final; isto não conclui violação.
- Perfil Noise+QUIC Linux: 205 pacotes e nenhuma licença de interesse (GPL/LGPL/MPL/WTFPL/CDLA/AGPL) no filtro consultado (P5). P1 consultou 623 pares crate/versão e encontrou 39 correspondências OSV no lockfile, incluindo dependências fora do perfil de biblioteca.
- P25 adiciona um snapshot CycloneDX para o perfil Noise+QUIC Linux; não existe SBOM abrangente. As licenças e avisos dos membros transitivos, bindings e demais perfis/alvos precisam ser consolidados.

## Arquitetura, interfaces e confiança

- A aplicação escolhe transportes, segurança, muxer, discovery e comportamentos. Kademlia, relay, AutoNAT e mDNS são composição opcional; não foi fixada uma topologia ou serviço externo obrigatório para Ideal Mesh.
- Peer ID deriva da chave pública. Noise XX e TLS autenticam a identidade de peer nos perfis revisados; o Swarm verifica o Peer ID de destino. O builder pode receber uma identidade existente, mas não persiste automaticamente a identidade gerada. Armazenamento, ACL, backup, recuperação, rotação e revogação cabem ao consumidor.
- A feature `plaintext` existe em `full`; o handshake não assina identidade nem cifra o canal, e o crate o descreve como inseguro/para testes. O perfil privado deve excluí-la explicitamente e falhar fechado. A biblioteca não define identidade de serviço ou autorização de aplicação.
- Não há daemon/control API local equivalente aos demais candidatos. IPC, autorização local, atualização do executável e exportação de telemetria ficam com o aplicativo. A feature opcional `metrics` não está ativa no perfil P25 Noise+QUIC; o workspace tem crate/exemplos de observabilidade, que não ligam envio remoto na facade selecionada. P27 catalogou 28 alvos `custom-build` transitivos no grafo; P28 priorizou `aws-lc-sys` (CMake/subprocesso) e `ring` (build nativo). P29 confirmou `prebuilt-nasm` e ausência de `bindgen`/`fips` nas features de `aws-lc-sys` para o perfil Noise+QUIC: tenta detectar AWS-LC sistêmico e, no build de fonte, escolhe `cc` ou CMake conforme disponibilidade/configuração; o ramo NASM pré-montado não se aplica a Linux x86_64. O assembly pré-gerado de `ring` evita Perl/NASM nesse pacote publicado. P30 encontra testes `--all-features`, `--no-default-features`, MSRV 1.88.0 e alguns alvos cross no CI, sem entrada dedicada `noise,quic` na matriz seletiva observada. O workflow interop libera credenciais S3 apenas a push/PR da mesma origem, mas chama actions remotas `@master`; resultados e políticas externas não foram verificados. Os demais scripts e toolchains do host seguem pendentes. Uma busca P0 encontrou `extern "C"` em transportes WebSys; revisão de `unsafe`/FFI completa permanece pendente.
- P2 encontrou um caminho potencial no cliente QUIC/Rustls associado a RUSTSEC-2026-0349, sob condições da negociação e do peer; `snow 0.10.0`/RUSTSEC-2026-0626 também exige revisão. `quinn-udp` depende de alvo. `zip` do lockfile foi localizado em membro de teste, não na biblioteca analisada. Não se confirmou exploração.

## Requisitos Ideal Mesh

- [P32 — scripts de build](../analysis/A00-P32-BUILD-SCRIPT-NETWORK-SCREEN-2026-12-11.md): nos 28 alvos `custom-build` do perfil não foram encontrados clientes de rede ou downloads; menções de `git submodule update` no AWS-LC são mensagens de erro. Isso não verifica CMake, compiladores ou wrappers.
- [P34 — subprocessos](../analysis/A00-P34-BUILD-SUBPROCESS-INVENTORY-2026-12-11.md): AWS-LC concentra chamadas a ferramentas em helper dinâmico; seleção depende de alvo/features. No perfil Linux Noise+QUIC, P29 não encontrou features `bindgen`/`fips` e o ramo NASM Windows não se aplica. Nenhum subprocesso foi executado.
- [P35 — matriz e bancada](../analysis/A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md): o perfil P25 permanece Linux x86_64 `noise,quic`; CI declara WASM, Apple e Windows, com `--all-features` em parte da matriz. Ela não valida diretamente a combinação P25 nem oferece evidência de resultado.
- [P36 — auxiliares AWS-LC](../analysis/A00-P36-NATIVE-HELPER-SOURCE-REVIEW-2026-12-11.md): AWS_LC_SYS_NO_PREGENERATED_SRC força CMake e habilita Go/Perl; no caminho pregenerado, as flags desligam ambos. O perfil não tem fips/bindgen, e os overrides efetivos P25 não foram preservados.
- [P37 — geradores AWS-LC](../analysis/A00-P37-AWSLC-GENERATOR-REVIEW-2026-12-11.md): o Go lê arquivos .errordata locais e escreve err_data.c no diretório de build; Perl é condicional e gera assembly no diretório CMake. A busca lexical não achou marcadores diretos de rede, sem execução ou comprovação do egress.
- [P38 — unsafe/FFI no perfil Linux](../analysis/A00-P38-RUST-LIBP2P-UNSAFE-FFI-REVIEW-2026-12-11.md): no código próprio do perfil noise,quic não apareceram blocos unsafe; extern C está em WebSys/WASM e há unsafe em benchmark. FFI transitiva de aws-lc-sys, ring e libc permanece sem revisão.
- [P39 — caminhos FFI transitivos](../analysis/A00-P39-RUST-LIBP2P-TRANSITIVE-FFI-MAP-2026-12-11.md): o perfil fixa ring-resolver em Noise e ring + rustls-aws-lc-rs em QUIC; aws-lc-rs usa aws-lc-sys. Foram localizados wrappers unsafe/FFI e implementações Send/Sync, mas contratos por função, aliasing, ABI e concorrência não foram auditados.
- [P40 — caminhos de configuração criptográfica](../analysis/A00-P40-RUST-LIBP2P-CRYPTO-CALLPATHS-2026-12-11.md): Noise nativo delega hash/cipher a Ring; QUIC configura rustls com AWS-LC e usa HMAC Ring para stateless reset. Os construtores TLS também configuram `KeyLogFile`, condicionado por `SSLKEYLOGFILE`; política ambiental e ACL por plataforma pendentes. Sem build/testes, negociação observada, nota ou adoção.
- [P41 — primitives Noise](../analysis/A00-P41-RUST-LIBP2P-NOISE-PRIMITIVES-2026-12-11.md): o padrão XX/SHA256/ChaChaPoly está coberto pelo `RingResolver`; RNG `StdRng` usa `make_rng` com fonte `ThreadRng`/`SysRng`. A saída crua DH `ss` é copiada para Snow sem zeroização explícita no método. Higiene de segredo pendente de revisão; sem prova de exposição, build, teste, nota ou adoção.
- [P42 — limpeza de segredos no Snow](../analysis/A00-P42-SNOW-NOISE-SECRET-CLEANUP-2026-12-11.md): a feature `zeroize` não existe em Snow 0.10.0; `dh_out`, temporários HKDF e chaining key `ck` são arrays sem limpeza explícita nas funções revistas. Backend Ring e recuperabilidade não foram auditados; questão de higiene, sem vulnerabilidade confirmada, build, nota ou adoção.
- [P43 — limpeza da chave no Ring](../analysis/A00-P43-RING-NOISE-KEY-CLEANUP-2026-12-11.md): Snow entrega ChaChaPoly a `LessSafeKey`; os tipos Rust examinados em Ring guardam a chave em array clonável sem `Drop`/zeroização explícitos e a troca de chave não mostra limpeza. Lacuna de higiene estática, sem prova de recuperação; assembly e temporários por alvo não cobertos.
- [P88 — limites de recursos](../analysis/A00-P88-RUST-LIBP2P-RESOURCE-ADMISSION-LIMITS-REVIEW-2026-12-11.md): as cotas de conexão vêm em `None` no default e as behaviours têm de ser compostas; o guard opcional de memória é admission-only, mantém a amostra antiga em falha e não reserva/evicta recursos. P25 Noise+QUIC não ativa essa feature.
| Critério | Evidência parcial | Lacuna |
|---|---|---|
| Motor de transporte | Composição modular e baseline Rust | Sem roteamento IP/daemon/política pronta; aplicação precisa escolher e integrar componentes |
| Recursos de conexão | Behaviours opcionais para limite por contagem e memória | P88: nenhum limite é global por default; guard de memória é admission-only e best-effort |
| Autenticação de peer | Noise/TLS vinculam chave e Peer ID no perfil seguro | Configuração incorreta, plaintext e destino não verificado precisam de teste negativo |
| Identidade/autorização | Peer ID fornecido ao comportamento | Identidade de serviço, grants, IPC e autorização por operação são responsabilidade do consumidor |
| Portabilidade | Rust nativo e diversos transports | Perfil de alvos, FFI WebSys, ARM64 e comportamento por SO pendentes |
| Licença/manutenção | MIT declarada; mantenedores observados | Lista de arquivos do crate e avisos de distribuição exigem revisão |

## Verificações, riscos e decisão

- **Executado:** leituras estáticas P0/P2/P14–P16, P32–P43 e P88, OSV/grafo de metadados P1/P5 e lista de pacote P9. **Não executado:** scripts/build upstream, testes, testes negativos, fuzzing, interop, benchmark ou hardware.
- **Riscos prioritários:** composição insegura de features; caminhos TLS/Noise nos advisories citados; limites de conexão/memória dependem da composição do consumidor (P88); persistência e controle local fora da biblioteca; licenças/avisos por pacote; cobertura `unsafe`/FFI.
- **Pontuação:** todos os critérios N/D. Nenhum veto final ou aprovação decidido.
- **Decisão:** pendente; baseline de transporte para comparação, sem aprovação para integração.
- **ADR/snapshot/rollback:** sem ADR de seleção, snapshot de build ou plano de fallback específico. Evidência parcial: [P0](../analysis/A00-P0-STATIC-REVIEW-2026-12-11.md), [P1](../analysis/A00-P1-OSV-TRIAGE-2026-12-11.md), [P2](../analysis/A00-P2-CALLPATH-REVIEW-2026-12-11.md), [P5](../analysis/A00-P5-LICENSE-PROFILE-REVIEW-2026-12-11.md), [P9](../analysis/A00-P9-PACKAGED-LICENSE-REVIEW-2026-12-11.md), [P14](../analysis/A00-P14-IDENTITY-AUTH-FIPS-FREENET-LIBP2P-2026-12-11.md), [P15](../analysis/A00-P15-LOCAL-CONTROL-REVIEW-2026-12-11.md), [P16](../analysis/A00-P16-SERVICE-IDENTITY-AUTH-REVIEW-2026-12-11.md), [P25/SBOM](../analysis/A00-P25-CARGO-SBOM-SNAPSHOTS-2026-12-11.md), [P26](../analysis/A00-P26-UPDATE-TELEMETRY-2026-12-11.md), [P27](../analysis/A00-P27-BUILD-INSTALL-SCRIPT-REVIEW-2026-12-11.md), [P28](../analysis/A00-P28-BUILD-SCRIPT-STATIC-SCREEN-2026-12-11.md), [P29](../analysis/A00-P29-NATIVE-BUILD-TOOLCHAINS-2026-12-11.md), [P30](../analysis/A00-P30-CI-WORKFLOW-REVIEW-2026-12-11.md), [P88](../analysis/A00-P88-RUST-LIBP2P-RESOURCE-ADMISSION-LIMITS-REVIEW-2026-12-11.md).
