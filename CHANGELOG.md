# Histórico de decisões (propostas; não releases de software)

## Preparação G0 / A00 — 11/12/2026 (sem release)

- G0 validado com Rust 1.100.1: toolchain e Cargo.lock fixados; formatação, seis testes e comandos de governança passaram em contêiner Linux x86_64.
- CI agora usa checkout imutável e Cargo com --locked.
- A00 começou com triagem documental de FIPS, Freenet e rust-libp2p; sem seleção ou código integrado.
- Sem mudança arquitetural; snapshots mantidos.

## Continuidade A00 — 11/12/2026 (sem release)

- Registrada leitura estática parcial dos commits de release de FIPS, Freenet e rust-libp2p, com diferenças de papel, riscos observados e limites da evidência.
- Consultados os lockfiles no OSV e mapeados caminhos normais/opcionais selecionados; advisories são indicadores, não prova de exploração ou alcance em runtime.
- Rastreados caminhos de entrada em FIPS, Freenet e rust-libp2p; QUIC/Rustls 0349 e Noise/snow 0626 permanecem focos potenciais, sem exploração confirmada.
- Comparados os patches upstream de rustls 0.23.46 (0349) e snow 0.10.2 (0626); nenhuma dependência ou lockfile foi atualizado.
- Inventariados 2.017 registros de metadados de pacote/licença em CSV; 11 declarações ausentes são de membros auxiliares/testes locais do workspace Freenet; sem verificação arquivo a arquivo ou parecer de compatibilidade.
- Cruzadas licenças com os grafos Linux padrão do FIPS/Freenet e perfil Noise+QUIC do libp2p; FIPS Linux alcança Rustables GPL e tun WTFPL, Freenet alcança dependências LGPL. Sem decisão jurídica ou nota.
- Conferidos manifests e arquivos convencionais de licença de sete crates nos perfis Linux: as declarações coincidem com P4; somente freenet-stdlib trouxe LICENSE.md nesta amostra. Sem inferência pela ausência de arquivo e sem conclusão jurídica.
- Varredura nominal recursiva da fonte extraída dos 1.354 crate/versões registry únicos do P4: 1.250 com nomes de licença/aviso correspondentes e 104 sem correspondência; 88 registros de workspace ficaram fora da varredura. Conteúdo não lido; sem análise de compatibilidade.
- Mapeados os 88 membros locais aos manifests nos SHAs P0; arquivos de nome correspondente existem nas três raízes de repositório, em duas pastas de pacote Freenet e na pasta do pacote FIPS; os três caminhos `license-file` de Freenet apontam a arquivos existentes. Sem verificar conteúdo ou inclusão no pacote publicado.
- Listados sem build os arquivos de publicação dos crates principais: FIPS inclui `LICENSE`, Freenet inclui `LICENSE.md`, enquanto a lista do crate libp2p não contém nome de licença/aviso. O manifest do libp2p declara MIT; sem conclusão jurídica.
- Ampliado P9 para sete crates em cinco candidatos: Iroh `iroh`/`iroh-relay` incluem `LICENSE-BSD3` e deixam os arquivos MIT/Apache da raiz fora da lista; Veilid `veilid-core`/`veilid-server` incluem `LICENSE.md`. O aviso BSD3 aponta código derivado de Tailscale; sem mapeamento completo de headers ou conclusão jurídica.
- Fixadas fontes de Iroh v1.6.0 e Veilid v0.5.8 e registrados os papéis distintos, manifests e caminhos Rustls. Iroh usa rustls 0.23.46; Veilid usa 0.23.43 no perfil padrão de `veilid-core`, sem `prefer-post-quantum` ativo nessa seleção. Sem classificação de vulnerabilidade ou nota.
- Revisadas identidade, persistência e autenticação estática de peers em Iroh e Veilid. Confirmados bind efêmero por padrão no Iroh, persistência cifrada da identidade interna do Veilid, VLD0 ativo e uma mensagem de erro do Veilid que inclui a chave secreta quando o par persistido não corresponde. A exposição posterior depende do tratamento do erro pelo chamador; sem nota ou aprovação.
- Seguido o caminho de assinatura do Veilid: NodeInfo assinado pela chave derivada no ID, envelope assinado/cifrado e associação ao peer info em RPC. Registrada exceção provisória de bootstrap e o requisito de configurar chaves para autenticar os registros; sem revisão de eclipse/Sybil, nota ou aprovação.
- Cruzadas as evidências P11/P12 com SECURITY.md, SPEC v0.8/v0.9 e requisitos históricos de identidade, serviços e chaves. Persistem N/D em E2EE por relays, anti-downgrade, IPC, Mesh Names e ciclos de rotação/revogação; o erro Veilid que contém a chave é risco à exigência de segredos redigidos se for propagado a logs/diagnósticos. O chamador não foi rastreado. Sem mudança de requisitos ou arquitetura.
- P14 rastreou identidade de peer, transporte seguro, política de ingresso e persistência em FIPS/Freenet/rust-libp2p. Identidade de serviço, revogação/recuperação e E2EE por relays continuam N/D; plaintext de libp2p é explicitamente inseguro para testes. Sem nota ou adoção.
- P15 revisou IPC e API local: acesso administrativo FIPS depende de grupo no Unix e é somente loopback no Windows; Freenet mantém API em loopback por padrão e exige hosted mode/token para isolamento por usuário; rust-libp2p delega controle local ao consumidor. Sem notas.
- P16 complementou identidade de serviço/autorização: FIPS usa alias local para ACL de peer; Freenet tem grant de usuário por contrato, durável/revogável e restrito ao cliente local; rust-libp2p entrega PeerId ao consumidor, que define a política. Grants Ideal Mesh e registros assinados continuam N/D; sem nota, adoção ou mudança arquitetural.
- P17 revisou PKARR `v9.0.0` no SHA fixado: nomes DNS derivados de chave, registros assinados, descoberta opcional de endpoints, TTL/cache e alternativas DHT/relay. Nomes humanos globais, grants por operação, recuperação/revogação de chave e operação dos relays continuam sem avaliação; sem nota, adoção ou mudança arquitetural.
- P18 conferiu a licença MIT e o arquivo LICENSE nos pacotes crates.io `pkarr 9.0.0` e `pkarr-relay 3.0.0`; os hashes dos artefatos/textos estão no relatório. Dependências transitivas e licenças em outros arquivos/formatos não foram avaliadas; sem nota, adoção ou mudança arquitetural.
- P19 rastreou a feature TLS RPK opcional do PKARR: a chave Ed25519 do servidor é conferida contra endpoints publicados por registro assinado. O helper não autentica o cliente; ciclo de chaves, autorização e runtime seguem pendentes. Sem nota, adoção ou mudança arquitetural.
- P20 examinou armazenamento da chave PKARR: segredo hexadecimal sem criptografia, `0600` após escrita em Unix e nenhum setter ACL Windows no helper; ativação efetiva de `zeroize` e ciclo de chave seguem sem prova. Sem nota, adoção ou mudança arquitetural.
- P21 consultou `cargo tree` no crate publicado PKARR `full`: `ed25519-dalek 3.0.0` aparece sem `zeroize`; membros relay/JS não declaram dalek diretamente. A árvore completa de todos os membros/targets não foi executada. Sem nota, adoção ou mudança arquitetural.
- P22 separou atualização assinada, TTL local e persistência DHT: outra chave cria outro TLD; endpoint pode apontar para outra chave, mas não fornece migração ou revogação interoperável. Sem nota, adoção ou mudança arquitetural.
- P23 conferiu as saídas do gate: revisões e licenças seguem parciais; faltam fichas completas, SBOM abrangente, laboratório/testes negativos, benchmarks, atlas de dependências, ADR de seleção e revisão humana. Matriz permanece N/D; sem código ou arquitetura alterados.
- P24 consolidou fichas parciais para FIPS, rust-libp2p e Freenet, preservando os papéis de rede, transporte e serviços; lacunas e riscos permanecem explícitos. Sem notas, build/teste de candidatos, adoção ou mudança arquitetural.
- P25 gerou snapshots CycloneDX dos perfis Linux padrão de FIPS/Freenet e Noise+QUIC de rust-libp2p (304/406/205 pacotes). Coleta offline/locked, sem build ou teste dos candidatos; conversor não versionado, notices e escopo A00 seguem incompletos. Matriz N/D e sem adoção.
- P26 revisou estaticamente update e telemetria: Freenet consulta GitHub e envia eventos por HTTP externo por padrão; FIPS mantém métricas no control socket; libp2p deixa atualização/exportação ao consumidor e não ativa `metrics` no perfil. Sem runtime, build, testes, pontuação ou adoção.
- P27 fez pré-revisão estática de build/install e contou 44/56/28 alvos `custom-build` nos perfis. No bootstrap shell Freenet, falta OpenSSL 3 faz o script avisar e continuar sem autenticar a assinatura Ed25519; instalador não executado. Revisão transitiva e gate seguem pendentes.
- P28 triou marcadores em 128 alvos de build: destacou Bindgen/libclang, D-Bus/pkg-config e C nativo no FIPS; jemalloc/zstd/Wasmtime no Freenet; AWS-LC/CMake e ring em libp2p. Leitura individual e laboratório continuam pendentes; sem build/teste.
- P29 leu oito crates nativas prioritárias: confirmou Bindgen/D-Bus no FIPS, C e ramos condicionais de Zstd/LZMA/jemalloc no Freenet, e seleção condicional de `cc`/CMake ou AWS-LC sistêmico. O restante dos scripts e a validação em laboratório seguem pendentes; sem execução.
- P30 leu workflows selecionados nos SHAs fixados: registrou CI multi-alvo e gate de action pins no FIPS, toolchain/release/signing no Freenet, e cobertura por features/ações mutáveis no libp2p. Segredos e políticas externas requerem revisão humana; nenhum workflow ou teste foi executado.
- P31 separou a assinatura normal por tag da validação manual Freenet: o signer é compilado antes dos segredos no release, mas o dispatch manual os mantém no ambiente durante `cargo build`. O manifesto de teste é restrito a fixture não instalável; nenhuma exfiltração foi observada ou testada.
- P32 pesquisou rede/download nos 128 scripts `custom-build` dos três perfis: não encontrou cliente HTTP/TCP, `curl`, `wget` ou fetch remoto; Git lê metadados locais. A busca não valida ferramentas invocadas nem prova build offline.
- P33 leu o ramo Windows de `tun 0.8.14`: há um `cargo metadata` filho sem flags de lock/offline e cópia de DLL de `wintun-bindings`. FIPS seleciona `tun` somente em Unix, então esse ramo não integra seus builds nativos Linux ou Windows analisados; rede e cross-compilação não foram observadas.
- P34 cruzou o catálogo Cargo com as árvores P25 e revisou marcadores de subprocessos nos 128 alvos `custom-build`: Git local, probes Rust, ferramentas nativas e caminhos opcionais/por alvo. Nenhum subprocesso foi executado; comportamento externo e offline continua sem prova.
- P35 consolidou matriz host/alvo dos workflows fixados e plano de bancada isolada: `--frozen`, cache Cargo separado, `CARGO_NET_OFFLINE=true`, rede negada no SO, toolchains fixadas e recibos. Plano documental; nenhum build foi autorizado ou executado.
- P36 revisou estaticamente CMake/Go do AWS-LC e configure/make do jemalloc, registrando overrides, escrita esperada em diretório temporário e ausência de download direto encontrado na varredura limitada. Ferramentas não executadas; gate A00 segue pendente.
- P37 leu estaticamente os geradores AWS-LC: Go trabalha sobre arquivos .errordata e stdout; Perl gera assembly em diretório de build. Busca lexical limitada não encontrou chamadas diretas de rede, sem execução ou comprovação de egress.
- P38 pesquisou o checkout rust-libp2p fixado: extern C aparece em WebSys/WASM e unsafe em benchmark; não foram encontrados blocos unsafe no código próprio do perfil Linux noise,quic. A revisão de FFI transitiva permanece pendente.
- P39 cruzou manifests P25 e localizou Ring em Noise/QUIC e AWS-LC via rustls; ambas as rotas incluem wrappers FFI/unsafe. O mapeamento não revisa contratos por função, segurança de memória nem ABI.
- P40 seguiu os construtores de Noise/QUIC e confirmou AWS-LC no rustls e uma chamada HMAC Ring para stateless reset. `KeyLogFile` pode gravar segredos se `SSLKEYLOGFILE` estiver definido; política por ambiente/plataforma segue pendente. Sem build, teste ou adoção.
- P41 vinculou Noise XX/SHA256/ChaChaPoly ao `RingResolver` e seguiu o RNG `rand 0.10.3`; no DH, o array de segredo compartilhado `ss` não é explicitamente zerado após cópia para o Snow. Lacuna de higiene a revisar, sem vulnerabilidade confirmada ou execução.
- P42 seguiu o valor para Snow 0.10.0: o perfil não seleciona zeroização, e os trechos de DH/HKDF mantêm arrays sem limpeza explícita. Questão de higiene a revisar com o backend Ring; sem recuperação de memória demonstrada, build ou adoção.
- P43 seguiu ChaChaPoly até Ring 0.17.14: os tipos Rust examinados armazenam a chave em array clonável sem `Drop`/zeroização explícitos; a substituição no Snow também não mostra limpeza explícita. Lacuna de higiene estática, sem prova de recuperação, vulnerabilidade confirmada, build ou adoção.
- P44 detalhou a ACL do FIPS: default-allow é documentado, allowlist estrita requer `ALL` em `peers.deny`, e uma falha de leitura na inicialização publica ACL vazia até retry. Risco operacional condicional; testes/build não executados, sem adoção.
- Matriz continua N/D; nenhum candidato aprovado, pontuado ou integrado. Sem mudança de arquitetura.
- 0.1: VPN P2P, infraestrutura voluntária, Go/AWL como referência.
- 0.2: Rust no núcleo, internet alternativa.
- 0.3: Rust-first, Send/Share, resiliência.
- 0.4: QUIC, HTTP/3, MASQUE, Wallet/Pay/Coin futura.
- 0.5: agentes, navegador, comércio e políticas.
- 0.6: hardware universal, SDK, perfis Full/Router/Edge/Legacy.
- 0.7: daemon com APIs, módulos isolados, Mesh Names, Mesh Host, Coolify, histórico/atlas e regras para agentes. Kit documental criado; não há runtime.
- 0.8: Rust nativo obrigatório em todo código próprio; ferramenta de governança portada como fonte candidata; atlas nativo planejado; kit unificado. Sem compilação Rust nesta entrega.

- 0.9: gate A00 de auditoria comparativa; 19 candidatos, matriz, ficha, critérios de seleção e snapshot. Nenhum núcleo escolhido ou integrado; testes Rust não executados.
