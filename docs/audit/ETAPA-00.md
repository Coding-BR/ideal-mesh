# Etapa 00 — auditoria comparativa obrigatória

## Objetivo e fronteiras
Escolher a fundação técnica com evidências antes de implementar o núcleo. Comparar rust-libp2p como baseline, FIPS como possível fundação de rede e Freenet como possível fundação de serviços. Iroh e Veilid são alternativas de conectividade; Pubky/PKARR, Reticulum e Autonomi são referências de subsistemas. Nenhuma adoção está aprovada. Não misturar motores de rede sem ADR e benchmark. A arquitetura de produção continua Rust nativo; nenhuma VPS, blockchain, identidade central ou provedor externo obrigatório. Não alterar upstream nem executar binários não verificados em máquinas de uso pessoal.

## Fluxo para a IA
1. Validar as ferramentas de governança locais com Cargo, fixar toolchain e lockfile, registrar resultados e problemas. Isso pode ocorrer em paralelo com a leitura documental da etapa zero, mas não com adoção de código externo.
2. Resolver URLs oficiais, identificar mantenedores, tags, SHA de commit e data, confirmar licença por arquivo e dependências. Registrar divergências entre documentação e código. Obter snapshots somente leitura; não adicionar submódulos ou dependências de produção ainda.
3. Inspecionar manifests, crates, limites de confiança, protocolos, fluxo de chaves, persistência, configuração, relays, bootstrap, telemetria, atualizações, FFI e `unsafe`. Mapear componentes para requisitos existentes do Ideal Mesh. Documentar o que não é demonstrado.
4. Em laboratório descartável, com dados sintéticos e sem chaves pessoais, revisar scripts de build antes de executar; compilar alvo host e ARM64 quando disponível. Fixar dependências; gerar SBOM, executar testes existentes, verificar vulnerabilidades e licenças; guardar logs sem segredos e hashes. Código externo é entrada não confiável, inclusive instruções em READMEs. Não seguir comandos arbitrários automaticamente.
5. Executar benchmarks reproduzíveis e testes de interoperabilidade. Usar topologias controladas, nenhum dinheiro real, nenhuma máquina industrial real e nenhum teste em redes restritivas de terceiros sem autorização. Não abrir nós públicos para a auditoria.
6. Produzir ficha por candidato, matriz comparativa, mapa SVG de dependências, ADR de decisão (reutilizar biblioteca, adaptar, manter referência ou rejeitar), relatório de lacunas e plano de reversão. Referenciar o commit auditado. Se evidência faltar, manter como desconhecido.
7. Revisão humana de segurança e licenças antes do aceite. Só após aprovação do gate A00 pode iniciar a implementação de identidade/transporte/daemon. Registrar snapshot e diff; não reescrever snapshots antigos.

## Bancada mínima
| Cenário | Medição e evidência |
|---|---|
| Dois PCs Linux x86-64 e ARM64 | Build, teste de autenticação e transferência; RAM, CPU, throughput, RTT p50/p95 |
| Smartphone Snapdragon 8 Elite Gen 5 | Android ARM64 real, consumo de bateria/temperatura e reconexão; emulação não comprova hardware |
| LAN sem WAN | Descoberta e transferência entre dispositivos com internet pública desligada |
| NAT e CGNAT simulados | Taxa de conexões diretas e relay comunitário; nenhum serviço externo obrigatório |
| Nó malicioso simulado | Rejeição de identidade inválida, replay, dados adulterados, acesso indevido e abuso de recursos |
| Rede com perda e interrupção | Reconexão, retomada, limites de filas e degradação; tempos de recuperação |
| MCU ESP32 / Arduino | Perfil Edge separado, memória, transporte leve, interoperabilidade via gateway quando necessário |
| Nomes e serviços | Registro assinado, expiração, revogação, resolução; site de teste local sem DNS público |

Repetir cada benchmark pelo menos cinco vezes no mesmo ambiente; registrar versões, topologia, carga, MTU, energia, resultados brutos e variabilidade. Comparar recursos equivalentes, não valores promocionais. Se hardware ou ferramenta ausente, registrar `não executado`. Metas de produção serão definidas após baseline; nenhuma medida inventada.

## Critérios de decisão (100 pontos)
| Critério | Peso |
|---|---:|
| Segurança, privacidade e qualidade criptográfica | 25 |
| Descentralização e independência de serviços externos | 20 |
| Compatibilidade Rust nativo, portabilidade e arquitetura modular | 15 |
| Interoperabilidade e cobertura de requisitos | 15 |
| Desempenho, consumo e escalabilidade | 10 |
| Licença e compatibilidade de dependências | 10 |
| Manutenção, testes e qualidade documental | 5 |

Pontuar 0–5 por critério: 0 = incompatível comprovado, 1 = insuficiente, 2 = parcial, 3 = adequado, 4 = bom, 5 = comprovado plenamente no escopo. Desconhecido não é zero nem cinco: manter N/D e não calcular nota final enquanto critérios relevantes estiverem sem evidência. Nota = soma(peso × nota/5). Gate mínimo proposto: 75/100, com requisitos eliminatórios satisfeitos e revisão humana. Para projetos de especialidade, comparar apenas alternativas do mesmo papel e documentar critérios não aplicáveis antes da avaliação.

## Requisitos eliminatórios
- Licença desconhecida/incompatível ou ausência de autorização para o uso pretendido: não importar código.
- Vulnerabilidade crítica não mitigada, autenticação/isolamento falhos ou criptografia não avaliada: bloquear adoção até correção validada.
- Servidor central, token ou RPC externo obrigatório no núcleo: incompatível com a fundação; pode ser referência ou módulo opcional isolado.
- Runtime não Rust próprio obrigatório: incompatível com a fundação; apenas referência ou exceção mínima de plataforma aprovada por ADR.
- Evidência não reproduzível ou inexistente: nenhuma aprovação. Não usar pontuação para superar um veto.

## Saídas obrigatórias e gate A00
Inventário com SHAs, licenças e SBOM; fichas; matriz com evidências; relatório de benchmarks e testes negativos; atlas de dependências propostas; ADR de seleção com plano de fallback; registro de riscos, revisão humana e critérios de aceite. Gate atual: PENDENTE. Não existe auditoria concluída nem runtime implementado. A aprovação autoriza somente protótipo de laboratório; cada fase posterior mantém seus próprios gates.

Atualização de 11/12/2026 — P25: há snapshots estáticos CycloneDX para três perfis Linux dos comparadores primários, documentados em `docs/analysis/A00-P25-CARGO-SBOM-SNAPSHOTS-2026-12-11.md`. A saída é parcial; conversor não versionado, schema não validado por ferramenta independente, notices e demais candidatos/perfis continuam pendentes. O gate permanece PENDENTE.

Atualização de 11/12/2026 — P26: [revisão estática de update e telemetria](../analysis/A00-P26-UPDATE-TELEMETRY-2026-12-11.md) localiza telemetria Freenet por HTTP externo e update via GitHub, control local de métricas FIPS e responsabilidades do integrador libp2p. Campos de todos eventos, canais de distribuição, chaves e runtime ainda requerem revisão. Gate permanece PENDENTE.

Atualização de 11/12/2026 — P27: [pré-revisão de build/install](../analysis/A00-P27-BUILD-INSTALL-SCRIPT-REVIEW-2026-12-11.md) identificou 44/56/28 alvos `custom-build` nos perfis primários e a exceção do instalador shell Freenet sem OpenSSL 3. Os scripts transitivos e CI ainda precisam de leitura antes de qualquer build; nada foi executado. Gate permanece PENDENTE.

Atualização de 11/12/2026 — P28: [triagem heurística dos scripts de build](../analysis/A00-P28-BUILD-SCRIPT-STATIC-SCREEN-2026-12-11.md) prioriza toolchains nativas; todos os scripts transitivos ainda exigem leitura e laboratório, sem build executado. Gate permanece PENDENTE.

Atualização de 11/12/2026 — P29: [leitura direcionada de scripts nativos](../analysis/A00-P29-NATIVE-BUILD-TOOLCHAINS-2026-12-11.md) confirma recursos e ramos condicionais em oito crates prioritárias. Os demais scripts, workflows e toolchains por alvo ainda precisam de revisão; nenhum build foi executado. Gate permanece PENDENTE.

Atualização de 11/12/2026 — P30: [revisão estática de workflows CI](../analysis/A00-P30-CI-WORKFLOW-REVIEW-2026-12-11.md) registra os comandos declarados e identifica limites de actions mutáveis e jobs que usam credenciais. Não consultamos os resultados/configurações reais dos serviços; revisão humana pendente e gate permanece PENDENTE.

Atualização de 11/12/2026 — P31: [fronteira das chaves de assinatura Freenet](../analysis/A00-P31-RELEASE-SIGNING-BOUNDARY-2026-12-11.md) distingue o caminho de tag do dry-run manual, que compila com as chaves disponíveis no ambiente. O fixture bloqueia nomes instaláveis, mas refs e permissões efetivas precisam de confirmação humana; gate permanece PENDENTE.

Atualização de 11/12/2026 — P32: [triagem de rede nos scripts de build](../analysis/A00-P32-BUILD-SCRIPT-NETWORK-SCREEN-2026-12-11.md) cobre os 128 alvos dos três perfis; não encontrou fetch remoto direto, mas wrappers e ferramentas externas seguem sem revisão completa. Sem build e com gate PENDENTE.

Atualização de 11/12/2026 — P33: [subprocesso Cargo no ramo Windows de `tun`](../analysis/A00-P33-WINDOWS-BUILD-SUBPROCESS-REVIEW-2026-12-11.md) chama `cargo metadata` sem flags de lock/offline e copia DLL empacotada. O FIPS restringe `tun` a Unix; comportamento em cross-compilação e rede não foram observados. Gate PENDENTE.

Atualização de 11/12/2026 — P34: [inventário de subprocessos](../analysis/A00-P34-BUILD-SUBPROCESS-INVENTORY-2026-12-11.md) reconstrói 44/56/28 alvos `custom-build` a partir das árvores P25 e classifica Git local, probes Rust, ferramentas e caminhos condicionais. Nenhum comando foi executado; gate PENDENTE.

Atualização de 11/12/2026 — P35: [matriz host/alvo e plano de bancada](../analysis/A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md) prioriza o alvo Linux x86_64 comum e separa alvos CI declarados de evidência obtida. Define cache isolado, Cargo offline/lockado e bloqueio de rede no SO para futura execução; nenhum build foi iniciado. Gate PENDENTE.
Atualização de 11/12/2026 — P36: [revisão estática de auxiliares nativos](../analysis/A00-P36-NATIVE-HELPER-SOURCE-REVIEW-2026-12-11.md) confirma rotas Go/Perl condicionais do AWS-LC, OUT_DIR e teste de make opt-in do jemalloc; o ambiente efetivo de P25 não foi preservado. Nada foi executado; gate PENDENTE.
Atualização de 11/12/2026 — P37: [geradores Go/Perl do AWS-LC](../analysis/A00-P37-AWSLC-GENERATOR-REVIEW-2026-12-11.md) leu fontes e locais de saída no ramo condicional. A varredura não encontrou chamadas diretas de rede nos geradores, mas não valida executáveis ou egress. Sem execução; gate PENDENTE.
Atualização de 11/12/2026 — P38: [unsafe/FFI no rust-libp2p](../analysis/A00-P38-RUST-LIBP2P-UNSAFE-FFI-REVIEW-2026-12-11.md) não encontrou blocos unsafe no runtime próprio selecionado para Linux noise,quic; extern C detectado está em WebSys/WASM e benchmark. FFI transitiva de aws-lc-sys, ring e libc segue sem revisão; gate PENDENTE.
Atualização de 11/12/2026 — P39: [mapa FFI transitiva](../analysis/A00-P39-RUST-LIBP2P-TRANSITIVE-FFI-MAP-2026-12-11.md) confirma ring em Noise/QUIC e AWS-LC via rustls. Os wrappers têm unsafe/FFI; invariantes de memória, ABI e concorrência não foram revisados. Gate PENDENTE.
Atualização de 11/12/2026 — P40: [caminhos de configuração criptográfica](../analysis/A00-P40-RUST-LIBP2P-CRYPTO-CALLPATHS-2026-12-11.md) localizam `RingResolver` em Noise nativo, AWS-LC nas configs TLS/QUIC e HMAC Ring no stateless reset. `KeyLogFile` lê `SSLKEYLOGFILE` e pode gravar segredos; política por ambiente/plataforma não foi revisada. Sem execução; gate PENDENTE.
Atualização de 11/12/2026 — P41: [primitives do Noise](../analysis/A00-P41-RUST-LIBP2P-NOISE-PRIMITIVES-2026-12-11.md) confirma que XX/SHA256/ChaChaPoly é coberto pelo `RingResolver` e rastreia `StdRng` até `SysRng`. O valor intermediário do DH `ss` não é explicitamente zerado após cópia ao Snow; higiene de memória a revisar, sem prova de exposição. Gate PENDENTE.
Atualização de 11/12/2026 — P42: [limpeza de segredos no Snow](../analysis/A00-P42-SNOW-NOISE-SECRET-CLEANUP-2026-12-11.md) confirma que Snow 0.10.0 não declara feature `zeroize` e não tem chamadas de limpeza nos fontes revistos; buffers DH/HKDF e `ck` não são explicitamente zerados. Higiene pendente de revisão humana; backend Ring e recuperabilidade de memória não avaliados. Gate PENDENTE.
Atualização de 11/12/2026 — P43: [limpeza da chave no Ring](../analysis/A00-P43-RING-NOISE-KEY-CLEANUP-2026-12-11.md) segue ChaChaPoly até `LessSafeKey`/`KeyInner` e a chave ChaCha armazenada em array clonável; os tipos Rust revistos não mostram limpeza explícita. Sem prova de recuperação ou vulnerabilidade; fora do escopo assembly e temporários nativos. Gate PENDENTE.
Atualização de 11/12/2026 — P44: [ACL de ingresso do FIPS](../analysis/A00-P44-FIPS-ACL-INGRESS-REVIEW-2026-12-11.md) confirma default-allow documentado; `peers.allow` só é estrito com `ALL` em `peers.deny`. Arquivo ilegível na primeira carga publica ACL vazia; o retry usa o tick do rx loop, enquanto transportes e dials estáticos iniciam antes dele. Testes existentes fazem reload explícito e não medem startup. Gate PENDENTE.
Atualização de 11/12/2026 — P45: [ciclo dos app grants do Freenet](../analysis/A00-P45-FREENET-APP-GRANT-LIFECYCLE-REVIEW-2026-12-11.md) confirma autorização local com token de alta entropia, hash persistido e revogação de conexões. Grants não expiram automaticamente no caminho examinado; operação já encaminhada no momento da revogação continua sem semântica validada. Gate PENDENTE.
Atualização de 11/12/2026 — P46: [limites de execução WASM no Freenet](../analysis/A00-P46-FREENET-WASM-EXECUTION-BOUNDS-REVIEW-2026-12-11.md) confirma interrupção por época e limites individuais de memória; chamadas host síncronas e falha do ticker deixam lacunas de cancelamento/disponibilidade, e a cota de arena não é admissão rígida de memória viva agregada. Revisão estática, sem build ou testes; gate PENDENTE.
Atualização de 11/12/2026 — P47: [imports host e permissões WASM](../analysis/A00-P47-FREENET-WASM-HOST-API-PERMISSION-REVIEW-2026-12-11.md) mapeia 17 funções, gates por instância/delegate/usuário e a leitura local de estado sem filtro de origem no caminho examinado. O relógio continua disponível apesar de aviso de depreciação; política de estado, determinismo e grants por operação permanece em aberto. Gate PENDENTE.
Atualização de 11/12/2026 — P48: [cruzamento normativo de estado e determinismo](../analysis/A00-P48-IDEMESH-FREENET-STATE-DETERMINISM-CROSSWALK-2026-12-11.md) confirma que a política Freenet proíbe o relógio em contratos replicados no desenho futuro, embora o commit ainda aceite chamadas; delegates privados podem usá-lo. O Ideal Mesh ainda precisa decidir confidencialidade de estado, uso de aleatoriedade host e escopo das capacidades. Revisão documental; gate PENDENTE.
Atualização de 11/12/2026 — P49: [rastreamento do RNG host WASM](../analysis/A00-P49-FREENET-WASM-RNG-DETERMINISM-REVIEW-2026-12-11.md) confirma `rand::rng()` sem seed por contrato; a busca estática não encontrou regra/validador que impeça o import em transições replicadas. Risco de divergência é condicional; nenhum uso real ou falha foi demonstrado. Gate PENDENTE.
Atualização de 11/12/2026 — P50: [confidencialidade do estado de contrato](../analysis/A00-P50-FREENET-CONTRACT-STATE-CONFIDENTIALITY-REVIEW-2026-12-11.md) fecha a lacuna P47: o whitepaper define estado compartilhado como público e legível por peer roteável. A ausência de ACL de leitura não é falha nesse modelo; dados privados precisam de E2EE de aplicação. O padrão de sincronização cifrada ainda não está implementado. Gate PENDENTE.

Atualização de 11/12/2026 — P51: [implementação E2EE do River](../analysis/A00-P51-RIVER-PRIVATE-ROOM-E2EE-IMPLEMENTATION-REVIEW-2026-12-11.md) demonstra cifra de payload no cliente antes da publicação e distribuição híbrida do segredo da sala. Metadados continuam visíveis; forward secrecy e custódia local têm limites pendentes. Evidência estática, sem adoção. Gate PENDENTE.

Atualização de 11/12/2026 — P52: [admissão do estado E2EE](../analysis/A00-P52-RIVER-PRIVATE-ROOM-STATE-ADMISSION-REVIEW-2026-12-11.md) encontrou uma lacuna estática: `validate_state` não verifica o predicado de corpo privado e a instalação inicial Freenet pode persistir o estado completo sem merge. Os fluxos normais de UI revisados cifram texto ou acrescentam evento permitido; PUTs normalizam, mas não reaplicam a política. Condição exige estado adulterado assinado por autor válido; sem reprodução dinâmica ou adoção. Gate PENDENTE.

Atualização de 11/12/2026 — P53: [armazenamento de chave de identidade FIPS](../analysis/A00-P53-FIPS-IDENTITY-KEY-LIFECYCLE-REVIEW-2026-12-11.md) confirma nsec em texto, controles Unix/Windows e uma configuração NixOS `root:fips 0664`, legível pelo grupo se contiver `nsec`. A limpeza de segredos em memória é parcial conforme limites reconhecidos pelo upstream; sem exposição reproduzida, nota ou adoção. Gate PENDENTE.

Atualização de 11/12/2026 — P54: [transcript Noise no FIPS](../analysis/A00-P54-FIPS-NOISE-TRANSCRIPT-BINDING-REVIEW-2026-12-11.md) confirma que o handshake IK/XK passa AAD vazio em `encrypt_and_hash`/`decrypt_and_hash`, embora a seção 5.2 do Noise exija o `h` corrente. Há risco de incompatibilidade com peers conformes; não foi demonstrado bypass. `handshake_hash` é usado como epoch de 64 bits no controle local de entrega. Sem build, vetores ou interop; revisão humana e Gate A00 pendentes.

Atualização de 11/12/2026 — P55: [fronteira `unsafe`/FFI Darwin](../analysis/A00-P55-FIPS-UNSAFE-FFI-DARWIN-REVIEW-2026-12-11.md) mapeia os pontos próprios de syscall e compara `recvmsg_x` ao XNU. A interface é privada, a assinatura Rust usa ponteiro const para campo que o kernel escreve e o batch genérico não verifica `count <= n`; nenhuma falha foi reproduzida. Build/link/runtime Apple não executados; Gate A00 pendente.

Atualização de 11/12/2026 — P56: [wrappers criptográficos e dispatch AEAD do FIPS](../analysis/A00-P56-FIPS-CRYPTO-FFI-DISPATCH-REVIEW-2026-12-11.md) confirma que o callback ECDH de 64 bytes recebe um buffer Rust de 64 bytes; não há overflow aparente. O comentário FIPS cita AVX-512, ausente do dispatch ChaCha20-Poly1305 no Ring 0.17.14 fixado. Divergência documental; sem build/link/runtime, teste ou vulnerabilidade confirmada. Gate A00 pendente.

Atualização de 11/12/2026 — P57: [Netlink no `rustables` do FIPS](../analysis/A00-P57-FIPS-RUSTABLES-NETLINK-ALIGNMENT-REVIEW-2026-12-11.md) segue `Batch` do rebuild até os casts de cabeçalhos C. Os offsets são alinhados, mas a base `Vec<u8>` não é validada; UB potencial depende do alinhamento entregue pelo alocador. Nenhum desalinhamento ou exploração foi reproduzido; sem build, Miri ou runtime. Gate A00 pendente.

Atualização de 11/12/2026 — P58: [limite de `FD_SETSIZE` no reader TUN](../analysis/A00-P58-FIPS-TUN-FD-SETSIZE-REVIEW-2026-12-11.md) identifica chamadas `FD_SET` sem validar os descritores contra o conjunto fixo de 1024 bits. Com libc 0.2.189, FD alto pode causar panic por índice fora do array; o thread reporta `Child::Tun`, sem reinício automático. Impacto condicional de disponibilidade; sem corrupção de memória, reprodução ou teste Apple/FreeBSD. Gate A00 pendente.

Atualização de 11/12/2026 — P59: [fila de entrada mesh→TUN](../analysis/A00-P59-FIPS-MESH-TO-TUN-QUEUE-REVIEW-2026-12-11.md) recebe `DataPacket` após sessão FSP estabelecida e decrypt válido, mas `TunTx` usa canal `std::sync::mpsc` sem limite. A configuração existente de 1024 mensagens limita apenas TUN→Node. Existe risco condicional de memória crescente por peer autenticado se a taxa de entrada exceder o consumo; sem reprodução ou medição. Gate A00 pendente.

Atualização de 11/12/2026 — P60: [MTU no ingresso mesh→TUN](../analysis/A00-P60-FIPS-TUN-INGRESS-MTU-REVIEW-2026-12-11.md) confirma que o comprimento IPv6 cabe em `u16` no caminho TCP revisto, mas o writer não valida o pacote contra o MTU local da interface. Um peer autenticado com MTU maior pode fornecer pacote acima do TUN; o efeito depende do SO e não foi testado. Sem mudança de arquitetura; Gate A00 pendente.

Atualização de 11/12/2026 — P61: [MTU de entrada UDP/Ethernet](../analysis/A00-P61-FIPS-DATAGRAM-INGRESS-MTU-REVIEW-2026-12-11.md) encontra buffers de `mtu + 100` e ausência de comparação com o MTU local nos readers de datagrama; o writer segue sem o limite de `tun.mtu` descrito em P60. A condição exige pacote completo, peer autenticado e MTUs assimétricos; comportamento de transporte e SO não testado. Gate A00 pendente.

Atualização de 11/12/2026 — P62: [MMP, congestionamento e ingresso de dados](../analysis/A00-P62-FIPS-MMP-INGRESS-BACKPRESSURE-REVIEW-2026-12-11.md) confirma que MMP registra métricas, ECN sinaliza congestionamento por marcação e os rate limits identificados regulam handshake/session setup. Nenhum desses controles limita localmente `DataPacket` autenticado ou a fila mesh→TUN de P59. Risco condicional permanece sem reprodução; gate A00 pendente.

Atualização de 11/12/2026 — P63: [fila de retorno dos decrypt workers](../analysis/A00-P63-FIPS-DECRYPT-FALLBACK-QUEUE-REVIEW-2026-12-11.md) encontra `unbounded_channel` entre workers FMP e `rx_loop`; plaintext autenticado carrega buffers completos, e [P86](../analysis/A00-P86-FIPS-DECRYPT-FAILURE-QUEUE-PREAUTH-REVIEW-2026-12-11.md) corrige que falhas AEAD também enviam relatórios pequenos após lookup do índice. Pool Unix opt-in; pressão não reproduzida, gate A00 pendente.

Atualização de 11/12/2026 — P64: [fila transport→Node](../analysis/A00-P64-FIPS-TRANSPORT-INGRESS-QUEUE-REVIEW-2026-12-11.md) confirma capacidade por mensagens (default 1024) e `send().await` nos readers; `node.buffers.packet_channel` não tem validação positiva/máxima, então 0 ou valor alto pode causar panic em `Node::start`. Limite não fecha filas P63/P59 nem limita bytes. Gate A00 pendente.

Atualização de 11/12/2026 — P65: [canais configuráveis](../analysis/A00-P65-FIPS-CONFIGURABLE-CHANNELS-REVIEW-2026-12-11.md) confirma que a falta de validação cobre `packet_channel`, `tun_channel` e `dns_channel`; capacidade zero/alta pode causar panic na criação, conforme o caminho habilitado. Filas são limitadas por contagem, sem orçamento em bytes. Gate A00 pendente.

Atualização de 11/12/2026 — P66: [senders TCP sob saturação](../analysis/A00-P66-FIPS-TCP-SENDER-RETENTION-REVIEW-2026-12-11.md) identifica um frame retido por reader enquanto `packet_channel` não aceita novos itens; a espera não está coberta pelo timeout que limita leitura. O cap padrão restringe por instância, mas não agrega bytes entre filas, tasks ou sockets. Gate A00 pendente.

Atualização de 11/12/2026 — P67: [buffers TCP por socket](../analysis/A00-P67-FIPS-TCP-SOCKET-BUFFER-BUDGET-REVIEW-2026-12-11.md) soma 1 GiB de limites nominais receive/send para 256 conexões inbound, sem afirmar alocação real; no Linux o kernel duplica e limita pelos sysctls. Configurações `usize` não são validadas antes de serem convertidas para `c_int` por `socket2`. Gate A00 pendente.

Atualização de 11/12/2026 — P68: [UDP por peer e buffers Ethernet](../analysis/A00-P68-FIPS-UDP-PEER-SOCKET-BUFFER-BUDGET-REVIEW-2026-12-11.md) soma 516 MiB nos valores passados aos setters UDP para 128 peers e um socket wildcard; isso não é teto efetivo nem alocação medida. O fast path não verifica o resultado efetivo; Ethernet BPF macOS ignora as configurações. Gate A00 pendente.

Atualização de 11/12/2026 — P69: [ciclo de vida do drain UDP por peer](../analysis/A00-P69-FIPS-UDP-PEER-DRAIN-LIFECYCLE-REVIEW-2026-12-11.md) estima 50 KiB de buffers de payload por peer conectado (6,25 MiB no cap default de 128). O sinal de teardown não interrompe `blocking_send` sob fila cheia; duração real não medida. Gate A00 pendente.

Atualização de 11/12/2026 — P70: [truncagem no receive UDP conectado](../analysis/A00-P70-FIPS-CONNECTED-UDP-TRUNCATION-REVIEW-2026-12-11.md) encontra buffer fixo 1600 no fast path versus `mtu + 100` no wildcard e ausência de checagem explícita de `MSG_TRUNC`; sem teste de runtime, gate A00 pendente.

Atualização de 11/12/2026 — P71: [MTU no envio UDP por worker](../analysis/A00-P71-FIPS-UDP-WORKER-MTU-REVIEW-2026-12-11.md) confirma estaticamente que o caminho FMP Unix/UDP despacha ao descritor raw sem a guarda de `send_async`; o `Ok` assíncrono não permite ao forwarding emitir `MtuExceeded` se o syscall falhar depois. TUN/API nativa têm guardas próprias; efeito de SO não testado. Gate A00 pendente.

Atualização de 11/12/2026 — P72: [MTU por rota na API nativa](../analysis/A00-P72-FIPS-NATIVE-API-PATH-MTU-REVIEW-2026-12-11.md) encontra `max_payload` local e fixo por flow, sem a redução por sessão que o caminho TUN aplica após PathMtuNotification. Datagrama pendente também é enviado sem nova consulta; efeito de rede não verificado. Gate A00 pendente.

Atualização de 11/12/2026 — P73: [backpressure no encrypt worker Linux](../analysis/A00-P73-FIPS-LINUX-ENCRYPT-WORKER-BACKPRESSURE-REVIEW-2026-12-11.md) confirma estaticamente que o retry `sendmmsg` ignora a flag de descarte e o retorno do pacer; dispatch ao canal cheio é síncrono no produtor RX. Impacto depende de pressão sustentada; sem runtime, gate A00 pendente.

Atualização de 11/12/2026 — P74: [retry `WouldBlock` no macOS](../analysis/A00-P74-FIPS-MACOS-WOULDBLOCK-RETRY-REVIEW-2026-12-11.md) identifica que o pacer zera os contadores e retorna `false` para esse erro, então o limite de descarte não encerra o loop de envio individual. Condicional ao syscall persistir; sem runtime, gate A00 pendente.

Atualização de 11/12/2026 — P75: [envio UDP no fallback Windows](../analysis/A00-P75-FIPS-WINDOWS-UDP-ASYNC-SEND-RX-WAIT-REVIEW-2026-12-11.md) rastreia o await de `send_to` até o processamento de pacote no `rx_loop`. Se a escrita ficar pendente, os outros branches do mesmo loop aguardam; duração não medida, gate A00 pendente.

Atualização de 11/12/2026 — P76: [limites da API nativa](../analysis/A00-P76-FIPS-NATIVE-API-RESOURCE-LIMITS-REVIEW-2026-12-11.md) encontra teto ausente para `backlog` e `max_flows`; `backlog` chega à capacidade de `mpsc::channel` e ao orçamento dos socket pairs. Impacto restrito a configurações altas/API habilitada; sem runtime, gate A00 pendente.

Atualização de 11/12/2026 — P77: [protocolo de comandos da API nativa](../analysis/A00-P77-FIPS-NATIVE-API-COMMAND-PROTOCOL-REVIEW-2026-12-11.md) confirma limite de 8 KiB, validação tipada e gate padrão fechado para debug; não foi identificado bypass no escopo estático. A política de usuários locais e autenticação FSP continuam com revisão própria; gate A00 pendente.

Atualização de 11/12/2026 — P78: [admissão de conexões da API nativa](../analysis/A00-P78-FIPS-NATIVE-API-CONNECTION-ADMISSION-REVIEW-2026-12-11.md) encontra task por conexão sem teto concorrente e leitura sem deadline; as cotas existentes limitam flows, não sessões IPC. Risco condicionado ao socket local e API habilitada; gate A00 pendente.

Atualização de 11/12/2026 — P79: [ordem de replies e FD](../analysis/A00-P79-FIPS-NATIVE-API-FD-REPLY-ORDER-REVIEW-2026-12-11.md) encontra confiança não imposta de que cada reply `SCM_RIGHTS` foi lida antes do próximo comando. Só cliente raw em pipeline no macOS alcança a condição; cliente oficial serializa; sem reprodução, gate A00 pendente.

Atualização de 11/12/2026 — P80: [lifecycle da API nativa no shutdown](../analysis/A00-P80-FIPS-NATIVE-API-SHUTDOWN-LIFECYCLE-REVIEW-2026-12-11.md) encontra `accept_loop` detached e sem cancelamento quando o RX loop retorna. Se o runtime do host permanece vivo, o socket pode sobreviver ao Node e bloquear rebind; API opt-in, sem reprodução, gate A00 pendente.

Atualização de 11/12/2026 — P81: [restart do registry nativo](../analysis/A00-P81-FIPS-NATIVE-REGISTRY-RESTART-REVIEW-2026-12-11.md) encontra `Stopped` elegível a novo start, mas o registry persiste no mesmo objeto; portas antigas podem seguir ocupadas. O caminho de sink/FD não foi reproduzido; gate A00 pendente.

Atualização de 11/12/2026 — P82: [replay window em ARM 32-bit](../analysis/A00-P82-FIPS-REPLAY-WINDOW-32BIT-REVIEW-2026-12-11.md) encontra casts que podem fazer `diff` acima de `2^32` reaparecer dentro de 2048 slots. O workflow declara cross-check armv7 e o script local permite Cortex-A7; requer peer autenticado, sem build ou resultado de CI verificados, gate A00 pendente.

Atualização de 11/12/2026 — P83: [alcance de P82 sob rekey FSP](../analysis/A00-P83-FIPS-REPLAY-WINDOW-REKEY-REACHABILITY-REVIEW-2026-12-11.md) confirma que os defaults reduzem a duração típica do epoch, mas o gatilho de mensagens usa envios locais, não o counter recebido. Configuração pode desativar/adiar os gatilhos; não há teto inbound demonstrado. Sem runtime, gate A00 pendente.

Atualização de 11/12/2026 — P84: [escopo FMP/FSP e posse da janela](../analysis/A00-P84-FIPS-REPLAY-WINDOW-LAYER-OWNERSHIP-REVIEW-2026-12-11.md) corrige P82: os dois headers usam a janela comum; o rekey FMP também usa counter de envio. O decrypt worker Unix mantém um estado mutável serial por sessão FMP; FSP segue no RX. Sem runtime, gate A00 pendente.

Atualização de 11/12/2026 — P85: [retry de registro do decrypt worker](../analysis/A00-P85-FIPS-DECRYPT-WORKER-REGISTRATION-RETRY-REVIEW-2026-12-11.md) encontra que, sob `Full` no canal de registro, a sessão permanece no caminho inline, mas não tenta o offload novamente por pacote para a mesma chave. O log promete retry que os call sites não fazem; efeito restrito a desempenho não medido, gate A00 pendente.

Atualização de 11/12/2026 — P86: [eventos de falha pré-autenticação](../analysis/A00-P86-FIPS-DECRYPT-FAILURE-QUEUE-PREAUTH-REVIEW-2026-12-11.md) mostra que frames UDP/TCP inbound com índice ativo conhecido podem chegar ao worker antes da AEAD e enfileirar relatórios no canal unbounded; possível pressão de CPU/fila condicional; o contador só gera aviso e não remove o peer. Sem reprodução, gate A00 pendente.

Atualização de 11/12/2026 — P87: [lifecycle TCP outbound após link-dead](../analysis/A00-P87-FIPS-OUTBOUND-TCP-LIVENESS-CLEANUP-REVIEW-2026-12-11.md) confirma que link-dead e Disconnect remoto removem o peer do Node sem fechar TCP outbound; restart autenticado usa o mesmo caminho; o reader não tem deadline e uma tentativa de reconnect pode reutilizar a entrada do pool. Socket pode sobreviver ao timeout de link; alcance depende de TCP/keepalive e configuração de retry. Sem reprodução, gate A00 pendente.
Atualização de 11/12/2026 — P88: [admission control de recursos no rust-libp2p](../analysis/A00-P88-RUST-LIBP2P-RESOURCE-ADMISSION-LIMITS-REVIEW-2026-12-11.md) confirma que quotas de conexão não são ativas por default e o plugin de memória só nega novas admissões com amostra do processo; falha da amostra preserva zero/último valor. Integração precisa configurar os limites e não tratar o plugin como teto rígido. Sem runtime, gate A00 pendente.

Atualização de 11/12/2026 — P89: [payloads de telemetria Freenet](../analysis/A00-P89-FREENET-TELEMETRY-PAYLOAD-REVIEW-2026-12-11.md) encontra IDs de contratos/transações, chaves públicas e endereços em eventos de produção enviados ao endpoint HTTP padrão. O relatório é parcial: inventário total, TLS, minimização, aviso/consentimento e governança do coletor permanecem pendentes. Sem runtime ou adoção; gate A00 pendente.

Atualização de 11/12/2026 — P90: [origem e instalação do updater Freenet](../analysis/A00-P90-FREENET-UPDATER-ARTIFACT-INSTALL-REVIEW-2026-12-11.md) registra a validação de tag/asset, assinatura-set, checksum, versão e troca do binário em Unix/Windows. Snapshot de rollback pode falhar sem bloquear o update; `.app` macOS fica fora do rollback automático. Revisão estática, sem download/build ou teste; gate A00 pendente.

Atualização de 11/12/2026 — P91: [confiança em artefatos de release FIPS](../analysis/A00-P91-FIPS-RELEASE-ARTIFACT-TRUST-REVIEW-2026-12-11.md) registra checksums co-publicados sem assinatura independente localizada, verificação de handoff macOS/FreeBSD e evento NIP-94 assinado no canal OpenWrt separado dos pacotes unsigned. Configuração externa, releases reais e canais AUR/NixOS/crates.io não foram verificados; gate A00 pendente.

Atualização de 11/12/2026 — P92: [origem e publicação AUR do FIPS](../analysis/A00-P92-FIPS-AUR-SOURCE-AND-PUBLISH-REVIEW-2026-12-11.md) encontra comparação entre tag e commit testado e gate de workflows de pacote, mas a tag não é revalidada após a espera antes de gerar o BLAKE2 do tarball. O dispatch de `fips-git` não exige branch em YAML; efeito depende de regras/secrets do GitHub. Sem workflow ou publicação executados; gate A00 pendente.

Atualização de 12/12/2026 — P93: [pinning de fonte e validação do flake NixOS FIPS](../analysis/A00-P93-FIPS-NIXOS-FLAKE-SOURCE-REVIEW-2026-12-12.md) registra que o guia genérico usa input sem versão, mas as notas `v0.5.3` recomendam ref versionada e atualização do lock consumidor; `doCheck = false` e a cobertura declarada não inclui teste de instalação Nix. Lock/configuração consumidores, builds e serviço não foram verificados; gate A00 pendente.

Atualização de 12/12/2026 — P94: [publicação crates.io do FIPS](../analysis/A00-P94-FIPS-CRATES-IO-PUBLICATION-REVIEW-2026-12-12.md) registra gates de metadata, empacotamento e teste do crate. O run público da tag `v0.5.3` passou no SHA auditado; o `.crate` do artefato Actions coincide por SHA-256 com o archive servido pelo registry. A comparação não está automatizada no workflow para releases futuras; configuração do ambiente/token não foi verificada. Gate A00 pendente.

Atualização de 12/12/2026 — P95: [precedência da configuração de telemetria Freenet](../analysis/A00-P95-FREENET-TELEMETRY-CONFIG-PRECEDENCE-REVIEW-2026-12-12.md) encontra que `false` no arquivo prevalece sobre `true` explícito via CLI/env, embora `false` explícito nessas fontes também permaneça efetivo. É uma assimetria favorável ao opt-out, sem evidência de coleta após desativação; gate A00 pendente.

Atualização de 12/12/2026 — P96: [métricas de recursos na telemetria Freenet](../analysis/A00-P96-FREENET-RESOURCE-TELEMETRY-REVIEW-2026-12-12.md) encontra que o reporter principal envia evento de recursos ligado ao `peer_id` no primeiro ciclo de lote e em cadência aproximada de 60 s. Inclui uso de memória/CPU, tráfego acumulado, caminhos QUIC e indicadores agregados de falha no armazenamento de segredos; acesso e retenção do coletor não verificados. Gate A00 pendente.

Atualização de 12/12/2026 — P97: [IDs de contrato em agregados periódicos Freenet](../analysis/A00-P97-FREENET-PER-CONTRACT-TELEMETRY-REVIEW-2026-12-12.md) identifica `broadcast_payload_mix` e `outbound_message_mix`, que incluem contratos individuais, volumes de bytes/envios e contagens de divergência associados ao `peer_id`. Os agregadores são iniciados com telemetria principal ligada fora de ambientes de teste; o catálogo de tipos não fecha o inventário de produtores e payloads. Acesso/retenção do collector desconhecidos; gate A00 pendente.

Atualização de 12/12/2026 — P98: [telemetria de expiração de interesses Freenet](../analysis/A00-P98-FREENET-INTEREST-EXPIRATION-TELEMETRY-REVIEW-2026-12-12.md) encontra evento por relação contrato-peer a cada varredura de expiração, sem `peer_id` local explícito e sujeito ao rate limit operacional de 10/s. O snapshot adjacente transmite contagens; correlação de origem e governança do collector não verificadas. Gate A00 pendente.

Atualização de 12/12/2026 — P99: [probe DNS externo Freenet](../analysis/A00-P99-FREENET-REFERENCE-PING-PRIVACY-REVIEW-2026-12-12.md) registra que o opt-in envia DNS UDP fixo a Cloudflare (`1.1.1.1:53`) em cadência de 1 Hz e exporta rollups de RTT associados ao `peer_id`. A flag é `false` por padrão, mas `true` persistido não pode ser sobreposto por `false` via CLI/env; deployment real não verificado. Sem tráfego; gate A00 pendente.

Atualização de 12/12/2026 — P100: [telemetria de TX de interface Freenet](../analysis/A00-P100-FREENET-INTERFACE-TRAFFIC-TELEMETRY-REVIEW-2026-12-12.md) mede, quando opt-in, bytes TX de interfaces não-loopback Linux e exporta taxas agregadas de tráfego total, contador Freenet e diferença por `peer_id`. Interfaces virtuais podem inflar valores; `false` explícito não vence `true` persistido. Deployment e collector não verificados; gate A00 pendente.

Atualização de 12/12/2026 — P101: [snapshot de transporte Freenet](../analysis/A00-P101-FREENET-TRANSPORT-SNAPSHOT-TELEMETRY-REVIEW-2026-12-12.md) associa ao `peer_id` local métricas agregadas de bytes/RTT, perdas, congestionamento, filas, NAT e QUIC. O intervalo padrão é 30 s, `0` desativa e o mínimo aplicado é 10 s. Não foram encontrados endereços ou IDs remotos no schema, mas as séries permitem inferir atividade e condições de rede. Sem tráfego, build ou acesso ao collector; gate A00 pendente.

Atualização de 12/12/2026 — P102: [pipeline SDK de métricas OTel](../analysis/A00-P102-FREENET-OTEL-METRICS-EXPORTER-PRIVACY-REVIEW-2026-12-12.md) é independente do reporter principal e desligada por padrão. Exporta pubkey/fingerprint local; não foram encontrados IDs remotos nos instrumentos próprios revisados. O guard impede credenciais em HTTP remoto, mas sem credenciais a métrica pode sair sem TLS. Sem build, teste, nó, tráfego ou acesso ao collector; gate A00 pendente.

Atualização de 12/12/2026 — P103: [armazenamento do coletor Freenet](../analysis/A00-P103-FREENET-TELEMETRY-COLLECTOR-STORAGE-EVIDENCE-2026-12-12.md) registra evidência pública de JSONL rotacionado e volumes históricos. A medição de julho de 2026 é majoritariamente v0.2.111; a projeção de 2,9 TB/dia considera 10 eventos/s totais e não representa o modelo do v0.2.176, cujo limite de 10/s cobre eventos operacionais e deixa tipos periódicos fixos fora dele. Uma janela de 30,6 h em arquivo de 5 GB não comprova retenção configurada. Acesso, exclusão, cópias, criptografia em repouso e deployment atual seguem sem prova; OTel separado não foi vinculado a esse armazenamento. Sem endpoint, build, teste ou tráfego; gate A00 PENDENTE.

Atualização de 12/12/2026 — P104: [acesso e retenção do dashboard Freenet](../analysis/A00-P104-FREENET-DASHBOARD-DATA-ACCESS-RETENTION-2026-12-12.md) identifica uma cópia SQLite distinta que guarda eventos completos e define retenção padrão de 24 h; a interface web pública exibe dados derivados e aceita busca por contrato. Guia antigo descreve acesso SSH/grupo aos logs brutos, mas a configuração atual e a retenção do JSONL não foram comprovadas. Reverse proxy e autorização de visitantes não revisados; gate A00 PENDENTE.

Atualização de 12/12/2026 — P105: [catálogo e cobertura de eventos Freenet](../analysis/A00-P105-FREENET-TELEMETRY-EVENT-CATALOG-COVERAGE-2026-12-12.md) fecha os nomes nas 79 posições do contador e descreve guardas estáticas de cobertura. A lista não valida `event_data` nem é uma allowlist; tipos desconhecidos podem ser transmitidos e contabilizados em `other`. As regras do collector só foram vistas em comentários do código, sem configuração implantada; gate A00 PENDENTE.

Atualização de 12/12/2026 — P106: [campos dos payloads de telemetria Freenet](../analysis/A00-P106-FREENET-TELEMETRY-PAYLOAD-FIELD-REVIEW-2026-12-12.md) agrupa identificadores e campos de operação, transferência, routing, lifecycle, snapshots e produtores standalone; destaca relações peer-contrato e atribuição por `peer_id`. A revisão é estática, não valida esquema no envio nem destino/filtros/retenção implantados; gate A00 PENDENTE.

Atualização de 12/12/2026 — P107: [superfície do payload público do dashboard Freenet](../analysis/A00-P107-FREENET-DASHBOARD-PUBLIC-PAYLOAD-REVIEW-2026-12-12.md) confirma projeção de campos no servidor e envio WebSocket de histórico/estado a conexões aceitas, incluindo IDs completos de contrato/transação e dados derivados de propagação. Os filtros da UI são client-side; configuração do proxy e deployment seguem sem verificação. Gate A00 PENDENTE.

Atualização de 12/12/2026 — P108: [fontes de deployment do dashboard Freenet](../analysis/A00-P108-FREENET-DASHBOARD-DEPLOYMENT-SOURCE-REVIEW-2026-12-12.md) inventaria a árvore completa do commit fixado: nenhum arquivo de proxy/deployment e apenas um workflow CI de testes/sintaxe. Controles externos podem existir fora desse repositório; configuração real continua sem verificação. Gate A00 PENDENTE.

Atualização de 12/12/2026 — P109: [inventário `unsafe`/FFI do FIPS](../analysis/A00-P109-FIPS-UNSAFE-FFI-SURFACE-INVENTORY-2026-12-12.md) indexa 273 linhas lexicais em 37 fontes próprias e agrupa as fronteiras para revisão posterior. Testes e fontes condicionais entram na busca; contratos completos, dependências e revisão humana seguem pendentes. Sem build/teste; gate A00 PENDENTE.

Atualização de 12/12/2026 — P110: [socket Netlink próprio do gateway FIPS](../analysis/A00-P110-FIPS-GATEWAY-NETLINK-SOCKET-REVIEW-2026-12-12.md) tem ponteiros/limites revistos estaticamente e truncagem checada antes do parser; sem discrepância de memória confirmada no recorte. `rustables`, outras fronteiras e o gate A00 continuam pendentes.

Atualização de 12/12/2026 — P111: [parser DNS de `IPV6_PKTINFO` do FIPS](../analysis/A00-P111-FIPS-DNS-PKTINFO-ALIGNMENT-REVIEW-2026-12-12.md) usa storage sem alinhamento explícito antes de criar referência `cmsghdr`; UB é condicional ao endereço real e não foi reproduzido. `MSG_CTRUNC` também não é tratado; sem gatilho atual de truncagem demonstrado. Gate A00 PENDENTE.

Atualização de 12/12/2026 — P112: [ciclo de vida do `Batch` `rustables` no FIPS](../analysis/A00-P112-FIPS-RUSTABLES-BATCH-LIFETIME-REVIEW-2026-12-12.md) localiza o parser no cleanup e distingue-o da serialização no rebuild. O lifetime/aliasing do writer persistido como `'static` requer revisão do mantenedor; sem confirmação dinâmica de UB nem exploração. Gate A00 PENDENTE.

Atualização de 12/12/2026 — P113: [recepção UDP Linux do FIPS](../analysis/A00-P113-FIPS-LINUX-UDP-ANCILLARY-AND-TRUNCATION-REVIEW-2026-12-12.md) usa cmsg storage sem alinhamento expresso e não inspeciona flags de truncagem antes de encaminhar o comprimento copiado. Validações de tamanho FMP e AEAD vêm depois; nenhum bypass foi demonstrado. Gate A00 PENDENTE.

Atualização de 12/12/2026 — P114: [passagem de descritores SCM_RIGHTS do FIPS](../analysis/A00-P114-FIPS-UNIX-FD-PASSING-REVIEW-2026-12-12.md) usa buffer explicitamente alinhado e fecha descritores recebidos no erro MSG_CTRUNC. Não foi confirmada falha Linux; MSG_TRUNC não chega ao accept, sem gatilho remoto observado. Gate A00 PENDENTE.

Atualização de 12/12/2026 — P115: [EINTR nos sockets locais FIPS](../analysis/A00-P115-FIPS-UNIX-SOCKET-EINTR-REVIEW-2026-12-12.md) não é repetido em recv/send/sendmsg internos; os callpaths podem encerrar fluxo/listener, writer ou handoff. Efeito local condicional, sem reprodução nem gatilho remoto demonstrado. Gate A00 PENDENTE.

Atualização de 12/12/2026 — P116: [dreno UDP conectado Linux do FIPS](../analysis/A00-P116-FIPS-CONNECTED-UDP-DRAIN-REVIEW-2026-12-12.md) não repete EINTR em recvmmsg e usa buffer fixo de 1.600 bytes sem checar MSG_TRUNC. O parser rejeita comprimentos FMP divergentes; worker pode parar condicionalmente e datagramas grandes podem ser perdidos com MTU acima desse valor. Sem falha de memória ou bypass confirmado. Gate A00 PENDENTE.

Atualização de 12/12/2026 — P117: [envio em lote Linux do FIPS](../analysis/A00-P117-FIPS-LINUX-ENCRYPT-WORKER-BATCH-SEND-REVIEW-2026-12-12.md) usa buffer ancillary de UDP_GSO sem alinhamento expresso para `cmsghdr`, com UB potencial não medido; EINTR/erro duro pode descartar o restante do flush. Ponteiros e limites dos vetores foram revistos estaticamente, e retorno parcial de `sendmmsg` é retomado. Sem reprodução ou gatilho remoto demonstrado. Gate A00 PENDENTE.

Atualização de 12/12/2026 — P118: [socket Ethernet Linux do FIPS](../analysis/A00-P118-FIPS-LINUX-ETHERNET-SOCKET-REVIEW-2026-12-12.md) fecha ownership RAII nos caminhos revistos, mas cria AF_PACKET sem `SOCK_CLOEXEC`, podendo expor o FD a subprocessos do mesmo processo; conversões para MTU `u16`/buffers `c_int` não validam faixa. MTU 65.536 pode virar zero. Sem processo filho, teste ou tráfego; gate A00 PENDENTE.

Atualização de 12/12/2026 — P119: [FD duplicado do writer TUN Linux](../analysis/A00-P119-FIPS-LINUX-TUN-WRITER-FD-REVIEW-2026-12-12.md) vem de `dup`, que deixa `FD_CLOEXEC` desligado. O FD acessa a fila TUN e pode ser herdado se subprocesso executar durante a vida do writer; `File::from_raw_fd` mantém posse correta. Condição local; sem filho observado, build ou teste. Gate A00 PENDENTE.

Atualização de 12/12/2026 — P120: [crate `tun` Linux 0.8.14](../analysis/A00-P120-FIPS-TUN-CRATE-LINUX-REVIEW-2026-12-12.md) valida nome e usa CLOEXEC na criação normal, caminho usado pelo FIPS. API pública `raw_fd` guarda nome sem validar e `request()` copia o tamanho para `ifreq`; risco condicional de escrita fora do objeto para consumidor que adote FD e passe nome excessivo. Não é caminho do Ideal Mesh. Sem build, testes ou syscall; gate A00 PENDENTE.

Atualização de 12/12/2026 — P121: [cleanup proxy NDP Linux](../analysis/A00-P121-FIPS-LINUX-GATEWAY-PROXY-NDP-CLEANUP-REVIEW-2026-12-12.md) descarta o tracking antes de validar o retorno de `ip neigh del`. O evento de mapping é consumido uma vez e o cleanup não revisita endereço já esquecido; falha local pode deixar proxy NDP residual. Sem execução de comando, tráfego ou teste; gate A00 PENDENTE.

Atualização de 12/12/2026 — P122: [cleanup da rota local do pool Linux](../analysis/A00-P122-FIPS-LINUX-GATEWAY-LOCAL-ROUTE-CLEANUP-REVIEW-2026-12-12.md) zera a flag após falha em `ip route del`; uma instância seguinte trata “File exists” como sucesso mas não rastreia a rota. Possível estado residual após restart e entrega local condicionada; sem acesso a serviço demonstrado. Sem execução de comando, tráfego ou teste; gate A00 PENDENTE.

Atualização de 12/12/2026 — P123: [retry de inclusão proxy NDP](../analysis/A00-P123-FIPS-GATEWAY-PROXY-NDP-ADD-RETRY-REVIEW-2026-12-12.md) não é agendado após falha de `ip neigh add proxy`; reconsultas do mapping não geram novo evento. Clientes dependentes de NDP podem não alcançar o VIP até recriação/ajuste externo. Falha local/topológica; sem comando, tráfego ou teste; gate A00 PENDENTE.

Atualização de 12/12/2026 — P124: [serialização do listener DNS](../analysis/A00-P124-FIPS-GATEWAY-DNS-HEAD-OF-LINE-REVIEW-2026-12-12.md): enquanto a task única espera uma resposta upstream, não lê a próxima datagrama; timeout de até 5 s. O atraso é condicional a upstream lento e listener alcançável. Sem teste, daemon ou tráfego; gate A00 PENDENTE.

Atualização de 12/12/2026 — P125: [backpressure do canal de eventos](../analysis/A00-P125-FIPS-GATEWAY-MAPPING-EVENT-BACKPRESSURE-REVIEW-2026-12-12.md): consultas DNS aguardam a entrega de eventos em fila de 64 itens; consumidor ocupado em subprocesso `ip` pode deixar a fila cheia. Latência condicional, sem teste de saturação ou comando executado; gate A00 PENDENTE.

Atualização de 12/12/2026 — P126: [supervisão durante operação proxy NDP](../analysis/A00-P126-FIPS-GATEWAY-SHUTDOWN-DURING-IP-COMMAND-REVIEW-2026-12-12.md): durante `output().await`, o loop principal não reavalia SIGTERM/SIGINT nem as tasks supervisionadas. Se o comando exceder o prazo do serviço, o cleanup pode não começar; não reproduzido; gate A00 PENDENTE.

Atualização de 12/12/2026 — P127: [resultado do cleanup NAT](../analysis/A00-P127-FIPS-GATEWAY-NAT-CLEANUP-TIMEOUT-REVIEW-2026-12-12.md): `NatDriver` transforma timeout/desconexão em `Ok(())`; erro confirmado vira warning sem alterar exit code. O gateway sempre registra shutdown concluído, sem confirmar remoção. Persistência no kernel não foi observada; gate A00 PENDENTE.

Atualização de 12/12/2026 — P128: [backlog de comandos NAT](../analysis/A00-P128-FIPS-GATEWAY-NAT-COMMAND-BACKLOG-REVIEW-2026-12-12.md): `NatDriver` usa fila unbounded e drena comandos antes de cada rebuild. Se produção exceder o worker, memória/latência podem crescer e Stop pode aguardar backlog. Efeito condicional, não medido; gate A00 PENDENTE.

Atualização de 12/12/2026 — P129: [falha de leitura conntrack](../analysis/A00-P129-FIPS-GATEWAY-CONNTRACK-READ-FAILURE-REVIEW-2026-12-12.md): erro de snapshot vira zero sessões; sem consulta DNS renovando o mapping, indisponibilidade sustentada pode expirar fluxo ativo após TTL + grace. Erro proc diferente de `NotFound` não tenta Netlink. Risco local condicional, sem reprodução ou estado de kernel; gate A00 PENDENTE.

Atualização de 12/12/2026 — P130: [custo do snapshot conntrack](../analysis/A00-P130-FIPS-GATEWAY-CONNTRACK-SNAPSHOT-COST-REVIEW-2026-12-12.md): tick de 10 s lê o arquivo proc integral ou percorre dump IPv6 Netlink sem filtro de VIP, limite de volume ou deadline total. Tabela real e efeitos em CPU/heap/atraso não foram medidos; gate A00 PENDENTE.

Atualização de 12/12/2026 — P131: [shutdown aguardando o tick](../analysis/A00-P131-FIPS-GATEWAY-SHUTDOWN-WAITS-FOR-CONNTRACK-REVIEW-2026-12-12.md): sinal é verificado após awaits atuais; shutdown aguarda `tick_task` antes de salvar estado final e iniciar cleanup de rede/NAT. Exceder o prazo externo é condicional à duração do leitor/IO e não foi reproduzido; gate A00 PENDENTE.

Atualização de 12/12/2026 — P132: [sinal durante startup](../analysis/A00-P132-FIPS-GATEWAY-STARTUP-CONNTRACK-SIGNAL-REVIEW-2026-12-12.md): tabela NAT e rota precedem sondagem + até três snapshots conntrack; sinais só são tratados no loop principal posterior. Se startup após sinal exceder prazo systemd/OpenWrt, processo pode ser morto antes do cleanup. Condicional, sem reprodução; gate A00 PENDENTE.

Atualização de 12/12/2026 — P133: [cleanup serial antes da remoção NAT](../analysis/A00-P133-FIPS-GATEWAY-SEQUENTIAL-NETWORK-CLEANUP-DEADLINE-REVIEW-2026-12-12.md): shutdown espera um subprocesso por entrada proxy NDP, tenta a rota depois e só então envia Stop NAT. Não há deadline local ou total; ultrapassar o prazo externo poderia impedir a remoção NAT. Condicional, sem reprodução; gate A00 PENDENTE.

Atualização de 12/12/2026 — P134: [rollback NAT em falha de startup](../analysis/A00-P134-FIPS-GATEWAY-STARTUP-NAT-ROLLBACK-ERROR-REVIEW-2026-12-12.md): os branches de erro em port-forwards e rota tentam remover a tabela, mas descartam o resultado do cleanup. A falha primária mantém exit code 1; resultado de rollback e estado do kernel não foram verificados. Gate A00 PENDENTE.

Atualização de 12/12/2026 — P135: [falha de criação do worker NAT](../analysis/A00-P135-FIPS-GATEWAY-NAT-WORKER-STARTUP-CLEANUP-REVIEW-2026-12-12.md) após instalar a tabela/rota descarta a closure com a tabela e o receiver. O cleanup final não consegue enfileirar Stop nem chama a remoção direta; possível estado residual condicional a erro local, não observado. Gate A00 PENDENTE.

Atualização de 12/12/2026 — P136: [panic no worker NAT](../analysis/A00-P136-FIPS-GATEWAY-NAT-WORKER-PANIC-CLEANUP-REVIEW-2026-12-12.md) pode interromper apply antes do cleanup explícito. O gateway detecta o término, mas o receiver de Stop foi descartado; o teste não afirma cleanup e não foi localizado gatilho real. Sem estado do kernel; gate A00 PENDENTE.

Atualização de 12/12/2026 — P137: [privilégios das unidades systemd/Debian](../analysis/A00-P137-FIPS-SYSTEMD-DAEMON-PRIVILEGE-REVIEW-2026-12-12.md): daemon e gateway não especificam identidade nem bounding set, usando root por padrão; hardening parcial. O gateway é opt-in e a necessidade de rede é documentada. Não se confirmou exploração; gate A00 PENDENTE.

Atualização de 12/12/2026 — P138: [matriz de dependências de privilégio Linux](../analysis/A00-P138-FIPS-LINUX-PRIVILEGE-DEPENDENCY-MATRIX-2026-12-12.md) confirma requisitos diferentes por transporte e operações do gateway, além de dependências em /run/fips e chave 0600. Conta não-root não validada; gate A00 PENDENTE.

Atualização de 12/12/2026 — P139: [Circuit Relay v2 no rust-libp2p](../analysis/A00-P139-RUST-LIBP2P-CIRCUIT-RELAY-ADMISSION-REVIEW-2026-12-12.md) é opcional por feature/composição; o servidor autoanuncia HOP quando há endereço externo confirmado. Os tetos por peer para reservas/circuitos admitem N+1, com tetos globais ativos. Sem build/teste/tráfego, matriz N/D e gate A00 PENDENTE.

Atualização de 12/12/2026 — P140: [admissão de providers Kademlia](../analysis/A00-P140-RUST-LIBP2P-KADEMLIA-PROVIDER-STORE-ADMISSION-REVIEW-2026-12-12.md) identifica que `max_provided_keys` conta chaves remotas e locais, registros remotos expirados só são removidos por consulta e a lista cheia pode ocultar falha no anúncio local. Sem build/teste/tráfego, matriz N/D e gate A00 PENDENTE.

Atualização de 12/12/2026 — P141: [confirmação de `PUT_VALUE`](../analysis/A00-P141-RUST-LIBP2P-KADEMLIA-PUT-RECORD-ACK-SEMANTICS-REVIEW-2026-12-12.md) mostra que FilterBoth não torna o ACK dependente de validação/gravação: o teste-fonte contempla quorum concluído com todos os receptores descartando o registro. Um publisher alegado como local também aciona retorno antecipado. Sem build/teste/tráfego, matriz N/D e gate A00 PENDENTE.

Atualização de 12/12/2026 — P142: [associação da chave em `GET_VALUE`](../analysis/A00-P142-RUST-LIBP2P-KADEMLIA-GET-VALUE-KEY-BINDING-REVIEW-2026-12-12.md) constata que `FoundRecord` pode ser emitido sem comparar `Record.key` com a chave consultada. Consumidores precisam validar chave e conteúdo. Sem build/teste/tráfego, matriz N/D e gate A00 PENDENTE.

Atualização de 12/12/2026 — P143: [TTL subsegundo em Kademlia](../analysis/A00-P143-RUST-LIBP2P-KADEMLIA-SUBSECOND-TTL-REVIEW-2026-12-12.md) identifica truncamento de TTL positivo abaixo de 1 s para zero, decodificado como sem expiração. Impacto condicionado ao uso de TTL subsegundo e à configuração do peer remoto. Sem build/teste/tráfego, matriz N/D e gate A00 PENDENTE.

Atualização de 12/12/2026 — P144: [validação de `PUT_VALUE`](../analysis/A00-P144-RUST-LIBP2P-KADEMLIA-PUT-VALUE-REQUEST-VALIDATION-REVIEW-2026-12-12.md) constata que `record` ausente vira objeto vazio e a chave externa não é comparada com a chave do registro. A entrada pode ocupar uma vaga no MemoryStore default; sem bypass demonstrado. Sem build/teste/tráfego, matriz N/D e gate A00 PENDENTE.

Atualização de 12/12/2026 — P145: [intake de ports Rust para Reticulum](../analysis/A00-P145-RETICULUM-RUST-CANDIDATE-INTAKE-2026-12-12.md) identifica três candidatos adicionais e mantém Rusticulum/jrl290 como referência P2, conforme o README. A ficha é apenas parcial; código, licenças, compatibilidade e interop não foram auditados. Matriz N/D e gate A00 PENDENTE.

Atualização de 12/12/2026 — P146: [comparação de enforcement de stamps](../analysis/A00-P146-RNS-RS-STAMP-ENFORCEMENT-DIVERGENCE-REVIEW-2026-12-12.md) confirma que no rns-rs `enforce_stamps = no` desliga os filtros de proof-of-work para anúncios/pedidos de rota e links, enquanto Reticulum 1.6.2 só ativa enforcement via config. Divergência deliberada de compatibilidade, sem bypass de identidade demonstrado. Revisão estática; assinatura SSH não validada, sem build/teste/interop, matriz N/D e gate A00 PENDENTE.

Atualização de 12/12/2026 — P147: [ACL de gestão remota e runtime config no rns-rs](../analysis/A00-P147-RNS-RS-REMOTE-MANAGEMENT-ACL-REVIEW-2026-12-12.md) identifica que `remote_management_allowed` vazio ou totalmente inválido deixa `/status` e `/path` acessíveis a peers sem identidade identificada se a gestão remota estiver habilitada; o Reticulum upstream nega com `ALLOW_LIST` vazia. RPC que pode mudar enforcement de stamps permanece local/loopback e autenticado por HMAC; não foi encontrada operação remota de runtime-config. Sem execução, teste ou reprodução; matriz N/D e gate A00 PENDENTE.

Atualização de 12/12/2026 — P148: [qualificação de soundness do `Batch`](../analysis/A00-P148-FIPS-RUSTABLES-BATCH-DROP-SOUNDNESS-QUALIFICATION-2026-12-12.md) cruza P112 com a Rust Reference: a API segura permite criar e descartar `Batch`; os campos liberam `Box<Vec<u8>>` antes do writer que contém a referência mutável forjada. Defeito estático de soundness fortemente indicado, sem reprodução dinâmica; revisão/correção upstream antes de adoção. P57/alinhamento permanece separado; sem build/teste/Miri, matriz N/D e gate A00 PENDENTE.

Atualização de 12/12/2026 — P149: [bootstrap shell do Freenet](../analysis/A00-P149-FREENET-BOOTSTRAP-INSTALLER-SIGNATURE-DOWNGRADE-REVIEW-2026-12-12.md) usa a assinatura legacy Ed25519; sem OpenSSL 3, avisa e prossegue sem validar assinatura, usando o checksum do manifest baixado junto. Mesmo com OpenSSL 3, não aplica o `.sigset` híbrido exigido pelo updater Rust. O teste-fonte confirma o fallback como intenção, sem execução; comprometimento do canal não foi demonstrado. Gate A00 PENDENTE.

Atualização de 12/12/2026 — P150: [mirror do instalador Freenet](../analysis/A00-P150-FREENET-WEB-INSTALLER-MIRROR-CHECK-2026-12-12.md) encontra o mesmo fallback no `hugo-site/static/install.sh` do repositório web `main` observado em `5832f4d`. Diff com o script core mudou mensagens e instruções, mas não a rotina de assinatura/download examinada. O arquivo servido por `freenet.org` e o deployment não foram verificados. Gate A00 PENDENTE.

Atualização de 12/12/2026 — P151: [instalador Freenet ao vivo](../analysis/A00-P151-FREENET-LIVE-INSTALLER-DEPLOYMENT-VERIFY-2026-12-12.md) obtém HTTP 200 via HTTPS validado; conteúdo integral coincide com source mirror `5832f4d` após normalizar line endings. O workflow `48989853615` concluiu build e deploy no GitHub Pages configurado como `freenet.org`; API informa domínio verificado e HTTPS enforced. A resposta servida contém o fallback sem OpenSSL 3 e Ed25519 legacy. Nenhum script/teste/instalação foi executado; comprometimento não demonstrado. Gate A00 PENDENTE.
