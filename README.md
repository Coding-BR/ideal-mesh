# Ideal Mesh — kit único v0.9 | Rust nativo

**Comece aqui.** Este pacote contém a especificação consolidada, histórico, mapas e código-fonte candidato das ferramentas de governança em Rust. Não é VPN, carteira, daemon ou rede funcional. Os snapshots 0.1–0.9 são propostas, não commits nem releases.

## Arquivos principais
- `docs/Ideal_Mesh_Documento_Final_v0.9.pdf`: documento integral com adendo normativo inicial.
- `docs/SPEC-v0.9.md`: regra atual, prevalece sobre o texto histórico.
- `AGENTS.md` e `SECURITY.md`: instruções obrigatórias para IA.
- CONTRIBUTING.md: fluxo de contribuição e gates.
- docs/analysis/BASELINE.md: análise inicial, estado real e próximas etapas.
- docs/analysis/G0-A00-START-2026-12-11.md: resultados G0 e triagem A00.
- docs/analysis/A00-P0-STATIC-REVIEW-2026-12-11.md: leitura estática parcial dos commits de release de FIPS, Freenet e rust-libp2p.
- docs/analysis/A00-P87-FIPS-OUTBOUND-TCP-LIVENESS-CLEANUP-REVIEW-2026-12-11.md: remoção por link-dead/Disconnect não fecha TCP outbound; leitura estática, sem reprodução.
- docs/analysis/A00-P88-RUST-LIBP2P-RESOURCE-ADMISSION-LIMITS-REVIEW-2026-12-11.md: limites de conexão exigem configuração/composição; guard opcional de memória é admission-only e best-effort.
- docs/analysis/A00-P89-FREENET-TELEMETRY-PAYLOAD-REVIEW-2026-12-11.md: payloads observados incluem chaves de contrato, IDs de transação e endereços de pares no canal HTTP padrão; inventário total segue pendente.
- docs/analysis/A00-P90-FREENET-UPDATER-ARTIFACT-INSTALL-REVIEW-2026-12-11.md: revisa allowlist de assets, manifest assinado, checksum e troca do binário; rollback varia por plataforma e não foi validado em runtime.
- docs/analysis/A00-P91-FIPS-RELEASE-ARTIFACT-TRUST-REVIEW-2026-12-11.md: checksums de release são co-publicados; o canal OpenWrt emite NIP-94 assinado, mas os pacotes seguem unsigned e a identidade pode ser efêmera.
- docs/analysis/A00-P92-FIPS-AUR-SOURCE-AND-PUBLISH-REVIEW-2026-12-11.md: compara o SHA da tag ao commit testado e aguarda os workflows de pacote; aponta janela condicional antes do hash do tarball e guarda de branch ausente no despacho manual `fips-git`.
- docs/analysis/A00-P93-FIPS-NIXOS-FLAKE-SOURCE-REVIEW-2026-12-12.md: flake fixa toolchain e dependências; release note recomenda input `v0.5.3`, mas o lock do consumidor não foi consultado; pacote Nix desativa testes e não tem instalação coberta no CI declarado.
- docs/analysis/A00-P94-FIPS-CRATES-IO-PUBLICATION-REVIEW-2026-12-12.md: a execução pública `v0.5.3` passou no SHA auditado e seu `.crate` coincide com o archive do registry; a comparação não é imposta pelo workflow para releases futuras.
- docs/analysis/A00-P95-FREENET-TELEMETRY-CONFIG-PRECEDENCE-REVIEW-2026-12-12.md: um `false` persistido impede reativação de telemetria por CLI/env; precedência conservadora, sem evidência de coleta após opt-out.
- docs/analysis/A00-P96-FREENET-RESOURCE-TELEMETRY-REVIEW-2026-12-12.md: evento periódico associa ao `peer_id` do nó uso de memória/CPU, tráfego e contadores agregados de falhas no armazenamento de segredos.
- docs/analysis/A00-P97-FREENET-PER-CONTRACT-TELEMETRY-REVIEW-2026-12-12.md: eventos periódicos associam IDs de contrato e contagens de bytes/envios ou divergências ao `peer_id`; o inventário completo segue pendente.
- docs/analysis/A00-P98-FREENET-INTEREST-EXPIRATION-TELEMETRY-REVIEW-2026-12-12.md: `interest_expired` liga contrato e peer por entrada expirada; o envelope não contém `peer_id` local e o evento está sujeito ao limite operacional.
- docs/analysis/A00-P99-FREENET-REFERENCE-PING-PRIVACY-REVIEW-2026-12-12.md: probe externo opcional envia DNS UDP fixo a cada segundo e atribui rollups ao `peer_id`; `true` no arquivo não pode ser desligado com `false` via CLI/env.
- docs/analysis/A00-P100-FREENET-INTERFACE-TRAFFIC-TELEMETRY-REVIEW-2026-12-12.md: probe opt-in envia taxas agregadas de TX do host associadas ao `peer_id`; em hosts com interfaces virtuais, o valor de tráfego externo ao Freenet pode ser um limite superior.
- docs/analysis/A00-P101-FREENET-TRANSPORT-SNAPSHOT-TELEMETRY-REVIEW-2026-12-12.md: `transport_snapshot` exporta métricas agregadas de transporte por `peer_id` local, sem ID/endereço remoto observado no schema; alta dimensionalidade ainda permite inferir atividade e condições de rede.
- docs/analysis/A00-P102-FREENET-OTEL-METRICS-EXPORTER-PRIVACY-REVIEW-2026-12-12.md: pipeline SDK separada, opt-in e sem IDs de peers remotos nos instrumentos revisados; envia chave pública do nó, e HTTP remoto sem credenciais ainda passa pelo cliente.
- docs/analysis/A00-P103-FREENET-TELEMETRY-COLLECTOR-STORAGE-EVIDENCE-2026-12-12.md: relatos públicos documentam arquivos JSONL rotacionados e volume histórico, mas não política de retenção/acesso; a projeção antiga não representa o rate limit do commit auditado.
- docs/analysis/A00-P104-FREENET-DASHBOARD-DATA-ACCESS-RETENTION-2026-12-12.md: código do dashboard armazena eventos completos em SQLite com retenção padrão de 24 h; a UI é pública, o acesso ao bruto é descrito como restrito e a retenção do JSONL segue incerta.
- docs/analysis/A00-P105-FREENET-TELEMETRY-EVENT-CATALOG-COVERAGE-2026-12-12.md: catálogo fixo tem 79 posições e guardas estáticas para nomes/produtores, mas não valida `event_data`; tipos desconhecidos ainda podem ser enviados e contados como `other`.
- docs/analysis/A00-P106-FREENET-TELEMETRY-PAYLOAD-FIELD-REVIEW-2026-12-12.md: relaciona IDs de peer/contrato, endereços e métricas dos grupos de payload; `network_efficiency_v1` é bloco aninhado no snapshot. O reporter não tem allowlist global de campos.
- docs/analysis/A00-P107-FREENET-DASHBOARD-PUBLIC-PAYLOAD-REVIEW-2026-12-12.md: o WebSocket projeta eventos, mas envia IDs completos de contrato/transação, hashes e relações/tempos derivados a cada cliente aceito; proxy/deployment e controles adicionais continuam sem verificação.
- docs/analysis/A00-P108-FREENET-DASHBOARD-DEPLOYMENT-SOURCE-REVIEW-2026-12-12.md: a árvore auditada não contém proxy/deployment; o único workflow é de testes e sintaxe. Infraestrutura de produção e controles externos permanecem fora da fonte disponível.
- docs/analysis/A00-P109-FIPS-UNSAFE-FFI-SURFACE-INVENTORY-2026-12-12.md: inventário lexical encontra 273 linhas `unsafe`/FFI em 37 arquivos `src` do FIPS fixado; inclui testes e alvos condicionais, sem fechar revisão de contratos.
- docs/analysis/A00-P110-FIPS-GATEWAY-NETLINK-SOCKET-REVIEW-2026-12-12.md: revisão estática estreita das chamadas libc/Netlink próprias do gateway FIPS; sem discrepância de memória confirmada nesse recorte, com P57 separado.
- docs/analysis/A00-P111-FIPS-DNS-PKTINFO-ALIGNMENT-REVIEW-2026-12-12.md: buffer ancillary sem alinhamento explícito antes de interpretar `cmsghdr`; potencial UB condicional, sem reprodução, e truncagem não tratada no filtro DNS fail-open.
- docs/analysis/A00-P112-FIPS-RUSTABLES-BATCH-LIFETIME-REVIEW-2026-12-12.md: separa o `Batch::send` do cleanup e o serializer do rebuild; registra lifetime/aliasing não validado do writer boxed, sem confirmar UB ou exploração.
- docs/analysis/A00-P113-FIPS-LINUX-UDP-ANCILLARY-AND-TRUNCATION-REVIEW-2026-12-12.md: segundo local de alinhamento ancillary condicional; flags de truncagem UDP não são verificadas antes do encaminhamento, com validações FMP posteriores e sem bypass demonstrado.
- docs/analysis/A00-P114-FIPS-UNIX-FD-PASSING-REVIEW-2026-12-12.md: o buffer SCM_RIGHTS declara alinhamento, a recepção fecha descritores no erro MSG_CTRUNC e não foi confirmada falha Linux; MSG_TRUNC não é exposto no caminho listener.
- docs/analysis/A00-P115-FIPS-UNIX-SOCKET-EINTR-REVIEW-2026-12-12.md: syscalls internos que retornam EINTR podem encerrar fluxo/listener ou parar o writer; consequência local condicional, sem reprodução. O cliente repete EINTR.
- docs/analysis/A00-P116-FIPS-CONNECTED-UDP-DRAIN-REVIEW-2026-12-12.md: dreno UDP conectado por peer encerra worker se recvmmsg retornar EINTR; buffer fixo de 1.600 bytes não segue MTU maior configurável. Parser FMP rejeita comprimento divergente; efeitos condicionais sem bypass confirmado.
- docs/analysis/A00-P117-FIPS-LINUX-ENCRYPT-WORKER-BATCH-SEND-REVIEW-2026-12-12.md: buffer `cmsghdr` do UDP_GSO não garante alinhamento e pode causar UB se o endereço estiver desalinhado; EINTR/erro duro pode descartar o restante do lote. Riscos condicionais, sem reprodução ou gatilho remoto demonstrado.
- docs/analysis/A00-P118-FIPS-LINUX-ETHERNET-SOCKET-REVIEW-2026-12-12.md: AF_PACKET sem `SOCK_CLOEXEC` pode ser herdado por subprocesso; MTU acima de 65.535 pode ser truncado na conversão para `u16`. Condições locais, sem falha de memória confirmada.
- docs/analysis/A00-P119-FIPS-LINUX-TUN-WRITER-FD-REVIEW-2026-12-12.md: o `dup` do FD TUN writer desliga `FD_CLOEXEC`; subprocesso pode herdar a fila de pacotes enquanto o writer estiver ativo. Condição local, sem filho observado ou gatilho remoto demonstrado.
- docs/analysis/A00-P120-FIPS-TUN-CRATE-LINUX-REVIEW-2026-12-12.md: `tun` 0.8.14 cria os FDs normais com CLOEXEC; a API pública `raw_fd` aceita nome sem limite antes de cópia em `ifreq`, risco condicional fora da configuração usada pelo Ideal Mesh.
- docs/analysis/A00-P121-FIPS-LINUX-GATEWAY-PROXY-NDP-CLEANUP-REVIEW-2026-12-12.md: falha de `ip neigh del` pode remover o IP do tracking antes de erro; o evento não é repetido e o cleanup final pode deixar proxy NDP residual no kernel.
- docs/analysis/A00-P122-FIPS-LINUX-GATEWAY-LOCAL-ROUTE-CLEANUP-REVIEW-2026-12-12.md: falha ao remover a rota local do pool perde o tracking; reinícios podem manter rota `local` sem a tabela NAT.
- docs/analysis/A00-P123-FIPS-GATEWAY-PROXY-NDP-ADD-RETRY-REVIEW-2026-12-12.md: erro ao adicionar proxy NDP é apenas registrado; mapping DNS existente não reemite o evento, então reconsultas não tentam de novo.
- docs/analysis/A00-P124-FIPS-GATEWAY-DNS-HEAD-OF-LINE-REVIEW-2026-12-12.md: listener DNS aguarda o upstream no único loop por até 5 s; consultas seguintes podem atrasar se o upstream estiver lento.
- docs/analysis/A00-P125-FIPS-GATEWAY-MAPPING-EVENT-BACKPRESSURE-REVIEW-2026-12-12.md: envio de evento de mapping aguarda espaço no canal de 64 itens; fila cheia e consumidor local lento podem prolongar a resposta DNS.
- docs/analysis/A00-P126-FIPS-GATEWAY-SHUTDOWN-DURING-IP-COMMAND-REVIEW-2026-12-12.md: loop principal aguarda subprocesso proxy NDP antes de rever sinais e falhas; parada pode exceder o prazo externo antes de iniciar cleanup.
- docs/analysis/A00-P127-FIPS-GATEWAY-NAT-CLEANUP-TIMEOUT-REVIEW-2026-12-12.md: timeout/desconexão retorna sucesso, erro confirmado vira warning sem ajustar exit code; o gateway sempre registra “shutdown complete”, sem garantir remoção da tabela.
- docs/analysis/A00-P128-FIPS-GATEWAY-NAT-COMMAND-BACKLOG-REVIEW-2026-12-12.md: NatDriver usa fila unbounded; produtor pode acumular comandos durante rebuild lento, e Stop entra atrás do backlog.
- docs/analysis/A00-P129-FIPS-GATEWAY-CONNTRACK-READ-FAILURE-REVIEW-2026-12-12.md: erro de leitura conntrack vira zero sessões; indisponibilidade sustentada, sem consulta DNS que renove o mapping, pode expirar mapping com fluxo ativo após TTL + grace. Efeito condicional, sem reprodução.
- docs/analysis/A00-P130-FIPS-GATEWAY-CONNTRACK-SNAPSHOT-COST-REVIEW-2026-12-12.md: coleta o conntrack integral do namespace a cada 10 s; o ceiling de mappings não limita custo conforme a tabela. Impacto em CPU/heap/tick não medido.
- docs/analysis/A00-P131-FIPS-GATEWAY-SHUTDOWN-WAITS-FOR-CONNTRACK-REVIEW-2026-12-12.md: shutdown aguarda a task do tick, que pode terminar leitura conntrack e gravação pendentes antes de cleanup; atraso além do prazo externo não foi reproduzido.
- docs/analysis/A00-P132-FIPS-GATEWAY-STARTUP-CONNTRACK-SIGNAL-REVIEW-2026-12-12.md: NAT/rota são instalados antes de até quatro leituras conntrack de startup, sem tratar sinal durante elas; SIGKILL antes do loop pode impedir cleanup. Condicional, sem reprodução.
- docs/analysis/A00-P133-FIPS-GATEWAY-SEQUENTIAL-NETWORK-CLEANUP-DEADLINE-REVIEW-2026-12-12.md: cleanup percorre serialmente as entradas proxy NDP e a rota antes de iniciar Stop NAT, sem deadline global; exceder o prazo externo pode impedir essa remoção. Duração e estado residual não foram observados.
- docs/analysis/A00-P134-FIPS-GATEWAY-STARTUP-NAT-ROLLBACK-ERROR-REVIEW-2026-12-12.md: falha ao instalar port-forwards ou rota dispara tentativa de apagar a tabela NAT, mas o resultado do rollback é descartado antes da saída com erro. Estado do kernel não verificado.
- docs/analysis/A00-P135-FIPS-GATEWAY-NAT-WORKER-STARTUP-CLEANUP-REVIEW-2026-12-12.md: se a criação da thread NAT falha após a tabela e rota serem instaladas, a closure é descartada; o receiver de Stop desaparece e o shutdown não chama o cleanup explícito da tabela. Erro local, estado residual não observado.
- docs/analysis/A00-P136-FIPS-GATEWAY-NAT-WORKER-PANIC-CLEANUP-REVIEW-2026-12-12.md: panic após início do worker pode pular o cleanup explícito; o teste-fonte confirma a sinalização, não a limpeza. Sem gatilho de produção ou estado do kernel confirmados.
- docs/analysis/A00-P137-FIPS-SYSTEMD-DAEMON-PRIVILEGE-REVIEW-2026-12-12.md: unidades systemd/Debian executam daemon/gateway como root por padrão e não declaram bounding set de capabilities; hardening parcial, sem exploração demonstrada.
- docs/analysis/A00-P138-FIPS-LINUX-PRIVILEGE-DEPENDENCY-MATRIX-2026-12-12.md: mapeia TUN, Ethernet/BLE, NAT, conntrack, sockets, chave e logs; a necessidade exata varia por perfil e a execução não-root ainda exige resolver propriedade de /run/fips e /etc/fips.
- docs/analysis/A00-P139-RUST-LIBP2P-CIRCUIT-RELAY-ADMISSION-REVIEW-2026-12-12.md: Circuit Relay v2 é opcional; o servidor pode autoanunciar HOP após endereço externo confirmado, e limites por peer admitem N+1. Sem build, testes ou tráfego.
- docs/analysis/A00-P140-RUST-LIBP2P-KADEMLIA-PROVIDER-STORE-ADMISSION-REVIEW-2026-12-12.md: no MemoryStore, a cota descrita para anúncios locais também conta chaves remotas; a expiração remota é limpa por consulta e a saturação por chave pode descartar o provider local retornando Ok. Sem build, testes ou tráfego.
- docs/analysis/A00-P141-RUST-LIBP2P-KADEMLIA-PUT-RECORD-ACK-SEMANTICS-REVIEW-2026-12-12.md: em FilterBoth, o quorum conta ACKs mesmo quando a aplicação descarta os registros; publisher alegado local retorna antes do filtro e também recebe ACK. Sem build, testes ou tráfego.
- docs/analysis/A00-P142-RUST-LIBP2P-KADEMLIA-GET-VALUE-KEY-BINDING-REVIEW-2026-12-12.md: `GET_VALUE` pode emitir `FoundRecord` sem comparar `Record.key` com a chave consultada; consumidores devem conferir a associação e validar o conteúdo. Sem build, testes ou tráfego.
- docs/analysis/A00-P143-RUST-LIBP2P-KADEMLIA-SUBSECOND-TTL-REVIEW-2026-12-12.md: TTL positivo abaixo de um segundo pode ser truncado para zero na serialização e decodificado como sem expiração; sem build, testes ou tráfego.
- docs/analysis/A00-P144-RUST-LIBP2P-KADEMLIA-PUT-VALUE-REQUEST-VALIDATION-REVIEW-2026-12-12.md: `PUT_VALUE` sem `record` pode virar registro vazio, e a chave externa não é comparada à interna. Lacuna de validação, sem bypass demonstrado. Sem build, testes ou tráfego.
- docs/analysis/A00-P145-RETICULUM-RUST-CANDIDATE-INTAKE-2026-12-12.md: triagem documental de três novos ports Rust de Reticulum, além do projeto WIP já inventariado; inventário passa a 22 candidatos. Sem auditoria de código, licença ou interop.
- docs/analysis/A00-P146-RNS-RS-STAMP-ENFORCEMENT-DIVERGENCE-REVIEW-2026-12-12.md: rns-rs permite desligar por config os filtros de proof-of-work de anúncios, pedidos de rota e links; divergência intencional para compatibilidade, sem bypass de identidade demonstrado. Sem execução ou teste.
- docs/analysis/A00-P147-RNS-RS-REMOTE-MANAGEMENT-ACL-REVIEW-2026-12-12.md: lista vazia em `remote_management_allowed` permite `/status` e `/path` sem identidade quando a gestão remota está habilitada; upstream nega nesse caso. O runtime config que muda stamps permanece no RPC local autenticado. Sem execução ou teste.
- docs/analysis/A00-P148-FIPS-RUSTABLES-BATCH-DROP-SOUNDNESS-QUALIFICATION-2026-12-12.md: qualifica P112 como defeito estático de soundness fortemente indicado: a API segura permite liberar o buffer boxed antes do writer com referência mutável. Sem reprodução dinâmica; revisão/correção upstream e gate A00 pendentes.
- docs/analysis/A00-P149-FREENET-BOOTSTRAP-INSTALLER-SIGNATURE-DOWNGRADE-REVIEW-2026-12-12.md: instalador shell usa assinatura legacy Ed25519 e, sem OpenSSL 3, aceita continuar com checksum de manifest não autenticado; updater Rust exige `.sigset` híbrido. Fallback confirmado no teste-fonte, não executado; canal não comprometido ou espelho externo não verificados.
- docs/analysis/A00-P150-FREENET-WEB-INSTALLER-MIRROR-CHECK-2026-12-12.md: o `hugo-site/static/install.sh` do repositório web no SHA `5832f4d` preserva o fallback de P149; difere do script core em UX, não nos blocos de assinatura/download. Endpoint servido e deployment permanecem sem prova.
- docs/analysis/A00-P151-FREENET-LIVE-INSTALLER-DEPLOYMENT-VERIFY-2026-12-12.md: endpoint HTTPS 200 e TLS válido; script servido coincide integralmente com o source mirror `5832f4d` após normalizar CRLF/LF. Deploy Pages confirmado; fallback de assinatura sem OpenSSL permanece ativo no instante observado. Sem execução ou instalação.
- docs/audit/FICHA-FIPS.md, FICHA-RUST-LIBP2P.md, FICHA-FREENET.md e FICHA-RETICULUM-RUST.md: fichas parciais; notas continuam N/D.
- docs/analysis/A00-P1-OSV-TRIAGE-2026-12-11.md: triagem OSV dos lockfiles e caminhos de dependências selecionados.
- docs/analysis/A00-P2-CALLPATH-REVIEW-2026-12-11.md: rastreamento parcial de caminhos de entrada e condições dos advisories.
- docs/analysis/A00-P3-UPSTREAM-FIX-REVIEW-2026-12-11.md: comparação dos patches upstream de Rustls e Snow, sem atualizações locais.
- docs/analysis/A00-P4-LICENSE-METADATA-2026-12-11.md: inventário preliminar das declarações de licença no metadata Cargo.
- docs/analysis/A00-P4-DEPENDENCY-LICENSES-2026-12-11.csv: 2.017 registros de pacote e licença para os três commits auditados.
- docs/analysis/A00-P5-LICENSE-PROFILE-REVIEW-2026-12-11.md: cruzamento de licenças com três perfis padrão/representativos de dependências.
- docs/analysis/A00-P6-LICENSE-FILE-SPOTCHECK-2026-12-11.md: checagem pontual dos manifests e arquivos convencionais de licença de sete crates nos perfis Linux.
- docs/analysis/A00-P7-LICENSE-FILE-INVENTORY-2026-12-11.md e A00-P7-LICENSE-FILES-2026-12-11.csv: varredura nominal das fontes extraídas dos crates registry no inventário P4.
- docs/analysis/A00-P8-WORKSPACE-LICENSE-FILE-REVIEW-2026-12-11.md e A00-P8-WORKSPACE-LICENSE-FILES-2026-12-11.csv: checagem nominal de manifests e arquivos dos 88 membros locais nos commits auditados.
- docs/analysis/A00-P9-PACKAGED-LICENSE-REVIEW-2026-12-11.md: arquivos que Cargo seleciona para sete crates em cinco candidatos.
- docs/analysis/A00-P10-IROH-VEILID-STATIC-INTAKE-2026-12-11.md: commits, papéis, manifests e triagem TLS inicial de Iroh e Veilid.
- docs/analysis/A00-P11-IDENTITY-KEYS-REVIEW-2026-12-11.md: identidade de peer, persistência de chaves, crypto kinds ativos e achado estático de exposição em erro do Veilid.
- docs/analysis/A00-P12-VEILID-PEER-AUTH-BOOTSTRAP-2026-12-11.md: assinatura de NodeInfo/envelopes, validação de peers RPC e exceção de confiança no bootstrap do Veilid.
- docs/analysis/A00-P13-IDENTITY-AUTH-REQUIREMENTS-MAP-2026-12-11.md: matriz de rastreabilidade entre identidade/autenticação de Iroh/Veilid e os requisitos normativos Ideal Mesh.
- docs/analysis/A00-P14-IDENTITY-AUTH-FIPS-FREENET-LIBP2P-2026-12-11.md: autenticação, autorização de peer, plaintext e persistência de identidade nos três candidatos P0.
- docs/analysis/A00-P15-LOCAL-CONTROL-REVIEW-2026-12-11.md: limites do control socket/API local e políticas de acesso no FIPS, Freenet e rust-libp2p.
- docs/analysis/A00-P16-SERVICE-IDENTITY-AUTH-REVIEW-2026-12-11.md: aliases/ACL de peer no FIPS, grants nativos por aplicação no Freenet e responsabilidade de autorização do consumidor no rust-libp2p.
- docs/analysis/A00-P17-PKARR-SIGNED-NAMES-REVIEW-2026-12-11.md: nomes DNS derivados de chave, registros assinados, descoberta de endpoints e limites de resolução do PKARR.
- docs/analysis/A00-P18-PKARR-LICENSE-PACKAGING-REVIEW-2026-12-11.md: licença declarada e presença de LICENSE nos crates Rust publicados de PKARR.
- docs/analysis/A00-P19-PKARR-TLS-ENDPOINT-AUTH-REVIEW-2026-12-11.md: vínculo opcional de Raw Public Key Ed25519 entre registro PKARR e servidor TLS.
- docs/analysis/A00-P20-PKARR-KEY-STORAGE-REVIEW-2026-12-11.md: formato do segredo, permissões de arquivo e follow-up sobre zeroização.
- docs/analysis/A00-P21-PKARR-ZEROIZE-FEATURE-REVIEW-2026-12-11.md: árvore Cargo do pacote PKARR `full`, sem `zeroize`; escopo e limites da verificação.
- docs/analysis/A00-P22-PKARR-KEY-ROTATION-REVOCATION-REVIEW-2026-12-11.md: identidade por chave, atualização, TTL/DHT e limites de rotação e revogação.
- docs/analysis/A00-P23-GATE-READINESS-REVIEW-2026-12-11.md: mapa das entregas A00 concluídas, parciais e pendentes; priorização por papel.
- docs/analysis/A00-P25-CARGO-SBOM-SNAPSHOTS-2026-12-11.md e docs/analysis/sbom/: snapshots CycloneDX de três perfis Linux dos comparadores primários; geração ainda não reprodutível byte a byte, gate permanece pendente.
- docs/analysis/A00-P26-UPDATE-TELEMETRY-2026-12-11.md: atualização, telemetria e metadados enviados nos comparadores primários; links fixados por SHA e limites estáticos.
- docs/analysis/A00-P27-BUILD-INSTALL-SCRIPT-REVIEW-2026-12-11.md: pré-revisão estática de build/install; 44/56/28 alvos transitivos ainda pendentes e divergência de assinatura no bootstrap shell Freenet.
- docs/analysis/A00-P28-BUILD-SCRIPT-STATIC-SCREEN-2026-12-11.md: triagem heurística dos alvos de build nativos e toolchains exigidas; não substitui leitura nem execução em laboratório.
- docs/analysis/A00-P29-NATIVE-BUILD-TOOLCHAINS-2026-12-11.md: leitura direcionada de oito crates confirma recursos e ramos condicionais dos perfis; não é resultado de build.
- docs/analysis/A00-P30-CI-WORKFLOW-REVIEW-2026-12-11.md: workflows dos três SHAs fixados, cobertura declarada, ações externas e limites de credenciais; sem execução ou status de runs.
- docs/analysis/A00-P31-RELEASE-SIGNING-BOUNDARY-2026-12-11.md: distingue assinatura de release por tag e validação manual Freenet; registra a exposição potencial durante o build e os controles do fixture.
- docs/analysis/A00-P32-BUILD-SCRIPT-NETWORK-SCREEN-2026-12-11.md: triagem estática dos 128 scripts transitivos não encontrou download/rede direta; wrappers e ferramentas externas permanecem fora da prova.
- docs/analysis/A00-P33-WINDOWS-BUILD-SUBPROCESS-REVIEW-2026-12-11.md: `tun 0.8.14` chama `cargo metadata` no ramo Windows; a dependência é excluída de builds nativos Windows do FIPS e o comportamento de rede não foi observado.
- docs/analysis/A00-P34-BUILD-SUBPROCESS-INVENTORY-2026-12-11.md: inventário estático de subprocessos nos 128 alvos `custom-build` dos perfis Linux P25, com condições e limites por plataforma.
- docs/analysis/A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md: matriz host/alvo declarada nos workflows fixados e política proposta para futura bancada isolada; nenhum build foi executado.
- docs/analysis/A00-P36-NATIVE-HELPER-SOURCE-REVIEW-2026-12-11.md: revisão estática das rotas AWS-LC/CMake/Go e jemalloc/configure/make; comandos não executados e gate A00 pendente.
- docs/analysis/A00-P37-AWSLC-GENERATOR-REVIEW-2026-12-11.md: leitura estática dos geradores Go/Perl do AWS-LC, entradas e saídas locais; nenhum gerador executado.
- docs/analysis/A00-P38-RUST-LIBP2P-UNSAFE-FFI-REVIEW-2026-12-11.md: varredura estática de unsafe/FFI no código próprio para o perfil Linux noise,quic; dependências transitivas seguem pendentes.
- docs/analysis/A00-P39-RUST-LIBP2P-TRANSITIVE-FFI-MAP-2026-12-11.md: rastreamento de ring/AWS-LC em Noise/QUIC; segurança das funções e bindings ainda sem auditoria.
- docs/analysis/A00-P40-RUST-LIBP2P-CRYPTO-CALLPATHS-2026-12-11.md: caminhos de configuração Noise/QUIC e risco condicionado de `SSLKEYLOGFILE`; sem execução ou adoção.
- docs/analysis/A00-P41-RUST-LIBP2P-NOISE-PRIMITIVES-2026-12-11.md: compatibilidade do padrão Noise, origem do RNG e limpeza do segredo DH; revisão estática, gate pendente.
- docs/analysis/A00-P42-SNOW-NOISE-SECRET-CLEANUP-2026-12-11.md: buffers DH/HKDF e estado Snow sem zeroização explícita nos caminhos revisados; higiene pendente, sem vulnerabilidade confirmada.
- docs/analysis/A00-P43-RING-NOISE-KEY-CLEANUP-2026-12-11.md: chave ChaChaPoly Ring em array clonável sem limpeza explícita nos tipos Rust revisados; lacuna de higiene, sem prova de recuperação de memória.
- docs/analysis/A00-P44-FIPS-ACL-INGRESS-REVIEW-2026-12-11.md: semântica default-allow, recuperação da ACL inicial pelo tick e relação com dials de startup; revisão estática, sem execução.
- docs/analysis/A00-P45-FREENET-APP-GRANT-LIFECYCLE-REVIEW-2026-12-11.md: ciclo de vida dos grants Freenet, gates locais, persistência, revogação e semântica ainda não provada para operação já encaminhada.
- docs/analysis/A00-P46-FREENET-WASM-EXECUTION-BOUNDS-REVIEW-2026-12-11.md: limites WASM do Freenet, interrupção por época, memória por instância e limites do timeout para chamadas host síncronas.
- docs/analysis/A00-P47-FREENET-WASM-HOST-API-PERMISSION-REVIEW-2026-12-11.md: imports host WASM, verificação de caller, escopo de segredos, leitura de estado, mensagens e permissões ainda dependentes de política.
- docs/analysis/A00-P48-IDEMESH-FREENET-STATE-DETERMINISM-CROSSWALK-2026-12-11.md: cruza estado compartilhado/privado, determinismo, relógio, aleatoriedade host e autorização por capacidade; sem decisão de adoção.
- docs/analysis/A00-P49-FREENET-WASM-RNG-DETERMINISM-REVIEW-2026-12-11.md: rastreia o RNG host exposto ao WASM e a ausência de validação determinística equivalente à do relógio nos caminhos examinados.
- docs/analysis/A00-P50-FREENET-CONTRACT-STATE-CONFIDENTIALITY-REVIEW-2026-12-11.md: confirma no whitepaper e no caminho GET que estado de contrato Freenet é público; conteúdo privado exige cifragem na aplicação.
- docs/analysis/A00-P51-RIVER-PRIVATE-ROOM-E2EE-IMPLEMENTATION-REVIEW-2026-12-11.md: verifica a cifra do payload no cliente e registra a qualificação de P52 sobre admissão no primeiro armazenamento.
- docs/analysis/A00-P52-RIVER-PRIVATE-ROOM-STATE-ADMISSION-REVIEW-2026-12-11.md: encontra lacuna condicionada entre filtro de corpo privado no merge River e instalação inicial Freenet; os fluxos normais da UI revisados cifram texto e normalizam PUTs, mas não reaplicam a política do corpo.
- docs/analysis/A00-P53-FIPS-IDENTITY-KEY-LIFECYCLE-REVIEW-2026-12-11.md: revisa persistência e limpeza da chave FIPS; compara pacotes e registra que a configuração NixOS é legível pelo grupo `fips` se contiver `nsec`.
- docs/analysis/A00-P54-FIPS-NOISE-TRANSCRIPT-BINDING-REVIEW-2026-12-11.md: identifica desvio do Noise no handshake FIPS (AAD vazio), risco de incompatibilidade e uso separado do hash como epoch local; sem bypass demonstrado.
- docs/analysis/A00-P55-FIPS-UNSAFE-FFI-DARWIN-REVIEW-2026-12-11.md: mapeia fronteiras `unsafe`/FFI e identifica assinatura `const` divergente do `recvmsg_x` privado do XNU e uma validação ausente de contagem; sem falha reproduzida.
- docs/analysis/A00-P56-FIPS-CRYPTO-FFI-DISPATCH-REVIEW-2026-12-11.md: confirma buffer de 64 bytes compatível com o callback ECDH personalizado e registra que o comentário FIPS cita AVX-512 ausente no dispatch Ring 0.17.14; sem vulnerabilidade confirmada.
- docs/analysis/A00-P57-FIPS-RUSTABLES-NETLINK-ALIGNMENT-REVIEW-2026-12-11.md: segue `rustables` no gateway FIPS e identifica casts de `Vec<u8>`/`&[u8]` para cabeçalhos C sem checagem da base alinhada; risco condicional de UB, sem reprodução no FIPS.
- docs/analysis/A00-P58-FIPS-TUN-FD-SETSIZE-REVIEW-2026-12-11.md: reader TUN macOS/FreeBSD chama `FD_SET` sem limitar os descritores a 1024; a implementação fixada de `libc` pode entrar em panic para FD alto, degradando o TUN sem memória corrompida demonstrada.
- docs/analysis/A00-P59-FIPS-MESH-TO-TUN-QUEUE-REVIEW-2026-12-11.md: segue dados de sessão FSP autenticada até a fila mesh→TUN; `std::sync::mpsc::channel()` não tem capacidade máxima, ao contrário do knob que limita só TUN→Node.
- docs/analysis/A00-P60-FIPS-TUN-INGRESS-MTU-REVIEW-2026-12-11.md: o cast do comprimento IPv6 permanece dentro de 16 bits no caminho TCP revisado; o writer TUN não aplica `tun.mtu` aos pacotes recebidos de peers.
- docs/analysis/A00-P61-FIPS-DATAGRAM-INGRESS-MTU-REVIEW-2026-12-11.md: UDP e Ethernet usam buffers de recepção com folga de 100 bytes sem checar o MTU local; combinado a P60, isso alcança também ingressos por datagrama.
- docs/analysis/A00-P62-FIPS-MMP-INGRESS-BACKPRESSURE-REVIEW-2026-12-11.md: MMP mede e sinaliza congestionamento, enquanto os rate limits encontrados protegem handshake/session setup; nenhum limita `DataPacket` autenticado nem a fila mesh→TUN descrita em P59.
- docs/analysis/A00-P63-FIPS-DECRYPT-FALLBACK-QUEUE-REVIEW-2026-12-11.md: no Unix com decrypt workers, plaintext autenticado retém buffers em `unbounded_channel`; P86 corrige o escopo porque AEAD inválida também publica pequenos `DecryptFailure` após lookup de índice.
- docs/analysis/A00-P64-FIPS-TRANSPORT-INGRESS-QUEUE-REVIEW-2026-12-11.md: a fila transport→Node é bounded por mensagens (default 1024) e readers aguardam espaço, mas não há limite por bytes nem validação para capacidade zero/alta que pode causar panic no start.
- docs/analysis/A00-P65-FIPS-CONFIGURABLE-CHANNELS-REVIEW-2026-12-11.md: a ausência de validação de capacidade alcança os três `node.buffers` (packet/TUN/DNS); todos criam canais Tokio bounded sem orçamento por bytes.
- docs/analysis/A00-P66-FIPS-TCP-SENDER-RETENTION-REVIEW-2026-12-11.md: em saturação, readers TCP mantêm um frame enquanto aguardam `packet_channel`; o timeout de leitura não cobre essa espera e o slot inbound fica ocupado até o envio resolver.
- docs/analysis/A00-P67-FIPS-TCP-SOCKET-BUFFER-BUDGET-REVIEW-2026-12-11.md: sockets TCP pedem 2 MiB para receive e send; 256 conexões totalizam 1 GiB em limites nominais por instância, antes dos ajustes do SO. Sem medição de memória efetiva.
- docs/analysis/A00-P68-FIPS-UDP-PEER-SOCKET-BUFFER-BUDGET-REVIEW-2026-12-11.md: o fast path UDP abre sockets por peer com buffers de 2 MiB receive/send; 128 peers mais o socket wildcard somam 516 MiB nos valores passados aos setters, sem ser teto efetivo ou memória medida. Ethernet Linux aplica seus knobs; BPF macOS usa buffer fixo e ignora os valores.
- docs/analysis/A00-P69-FIPS-UDP-PEER-DRAIN-LIFECYCLE-REVIEW-2026-12-11.md: drains UDP conectados alocam 50 KiB em buffers por peer; `blocking_send` pode atrasar sua saída e a liberação do fd sob saturação do canal.
- docs/analysis/A00-P70-FIPS-CONNECTED-UDP-TRUNCATION-REVIEW-2026-12-11.md: o receive conectado usa 1600 bytes fixos contra `mtu + 100` no wildcard; não verifica `MSG_TRUNC`, podendo divergir conforme MTU e plataforma.
- docs/analysis/A00-P71-FIPS-UDP-WORKER-MTU-REVIEW-2026-12-11.md: no Unix, o envio FMP por worker usa descritores raw sem a guarda MTU de `send_async` e retorna antes do syscall; falha posterior não chega ao ramo de forwarding que emite `MtuExceeded`. Efeito de rede não reproduzido.
- docs/analysis/A00-P72-FIPS-NATIVE-API-PATH-MTU-REVIEW-2026-12-11.md: a API nativa anuncia e aplica o MTU local dos transports, enquanto o TUN também aplica o MTU aprendido por sessão; flows nativos e datagramas pendentes não acompanham essa redução dinâmica.
- docs/analysis/A00-P73-FIPS-LINUX-ENCRYPT-WORKER-BACKPRESSURE-REVIEW-2026-12-11.md: o caminho Linux ignora `drop_on_backpressure` e o retorno do pacer no retry `sendmmsg`; sob pressão persistente, a fila de 1024 jobs pode deixar o dispatch síncrono bloquear o RX.
- docs/analysis/A00-P74-FIPS-MACOS-WOULDBLOCK-RETRY-REVIEW-2026-12-11.md: no macOS, o pacer zera os contadores para `WouldBlock`, então o limite de descarte não alcança esse erro e o envio individual segue em retry com `yield_now()`.
- docs/analysis/A00-P75-FIPS-WINDOWS-UDP-ASYNC-SEND-RX-WAIT-REVIEW-2026-12-11.md: no Windows, o fallback inline aguarda o `send_to` UDP dentro do processamento de pacote do `rx_loop`; se o socket não estiver pronto, outros branches do mesmo loop podem atrasar.
- docs/analysis/A00-P76-FIPS-NATIVE-API-RESOURCE-LIMITS-REVIEW-2026-12-11.md: a API nativa limita `pending_per_flow`, mas não põe teto em `backlog`/`max_flows`; `backlog` dimensiona um canal Tokio e buffers por listener, então valores extremos podem falhar durante `listen`.
- docs/analysis/A00-P77-FIPS-NATIVE-API-COMMAND-PROTOCOL-REVIEW-2026-12-11.md: o parser tem teto de linha, valida portas e limita `inject`; não identifiquei bypass estático. Os comandos de debug têm alcance node-wide, mas estão desligados por padrão.
- docs/analysis/A00-P78-FIPS-NATIVE-API-CONNECTION-ADMISSION-REVIEW-2026-12-11.md: cada conexão aceita ganha uma task sem cota concorrente ou timeout de inatividade. O risco é local, depende de API habilitada e não é coberto pelas cotas de flows.
- docs/analysis/A00-P79-FIPS-NATIVE-API-FD-REPLY-ORDER-REVIEW-2026-12-11.md: servidor mantém o FD até o próximo comando supondo que a reply anterior já foi lida; a biblioteca cliente serializa, mas cliente raw em pipeline pode violar essa premissa no macOS.
- docs/analysis/A00-P80-FIPS-NATIVE-API-SHUTDOWN-LIFECYCLE-REVIEW-2026-12-11.md: listener é task detached do RX loop; se o runtime do host continuar após Node parar, a API pode seguir ouvindo e impedir rebind do mesmo socket path.
- docs/analysis/A00-P81-FIPS-NATIVE-REGISTRY-RESTART-REVIEW-2026-12-11.md: `Stopped` permite reiniciar o mesmo Node, mas o registry de flows/ports não é recriado no stop/start; portas podem permanecer reservadas por entradas antigas.
- docs/analysis/A00-P82-FIPS-REPLAY-WINDOW-32BIT-REVIEW-2026-12-11.md: casts `u64`→`usize` antes do limite de replay podem aceitar counters antigos após alias em ARM 32-bit; o workflow declara cross-check armv7 e o script local permite Cortex-A7. CI, build e artefatos ARM32 não verificados.
- docs/analysis/A00-P83-FIPS-REPLAY-WINDOW-REKEY-REACHABILITY-REVIEW-2026-12-11.md: rekey default usa mensagens enviadas localmente ou idade da sessão, sem teto rígido sobre counter recebido; valores grandes/desativação podem adiar a rotação. P82 permanece condicional.
- docs/analysis/A00-P84-FIPS-REPLAY-WINDOW-LAYER-OWNERSHIP-REVIEW-2026-12-11.md: corrige P82 para counters FMP e FSP; analisa o ownership do replay no worker Unix e o rekey FMP. Não foi identificada concorrência entre janelas no caminho estático.
- docs/analysis/A00-P85-FIPS-DECRYPT-WORKER-REGISTRATION-RETRY-REVIEW-2026-12-11.md: sob fila cheia, a sessão segue pelo decrypt inline, mas os pacotes seguintes não repetem o registro do worker para a mesma chave; o log de retry não corresponde ao fluxo estático. Efeito de desempenho não medido.
- docs/analysis/A00-P86-FIPS-DECRYPT-FAILURE-QUEUE-PREAUTH-REVIEW-2026-12-11.md: frames UDP/TCP inbound com receiver index ativo chegam ao worker antes da AEAD e podem produzir relatórios pequenos no canal unbounded; o contador só gera aviso ao chegar a 20 e não remove o peer. Listener inbound ativo, índice conhecido/observável, workers ativos e excesso sobre o RX são precondições não reproduzidas.
- `architecture/atlas.html`: visualização documental offline com zoom, comparação e exportação. HTML/JS é apenas artefato documental; visualizador nativo Rust ainda planejado.
- `architecture/ideal_mesh_v0.9.svg`: mapa vetorial; `architecture/snapshots/`: nove versões históricas.
- `docs/historico/`: documentos anteriores preservados.
- `tools/mesh-architecture/`: ferramenta Rust candidata; sem dependência Python ativa.

## Etapa zero obrigatória
Leia `docs/audit/ETAPA-00.md` e `docs/audit/CANDIDATOS.md`; preencha as fichas e a matriz. Nenhum núcleo pode ser implementado antes do gate A00 aprovado.

## Primeira execução em ambiente com Rust stable (edição 2024)
```sh
cargo fmt --all -- --check
cargo test --locked --workspace
cargo run --locked -p mesh-architecture -- check
cargo run --locked -p mesh-architecture -- diff 0.8 0.9
cargo run --locked -p mesh-architecture -- atlas
cargo run --locked -p mesh-architecture -- receipt 0.9 x86_64 caminho/relatorio.json
```
O recibo exige Git limpo e relatório existente; é local e não assinado, não comprova a autenticidade do relatório. O workspace fixa Rust 1.100.1 em rust-toolchain.toml e versiona Cargo.lock; as dependências ainda exigem download inicial ou cache. G0 passou em 11/12/2026 no contêiner oficial rust:1.100.1-slim (Linux x86_64): formatação, 6 testes, validação de 9 snapshots, diff v0.8→v0.9 e geração do atlas. No Windows, cargo test parou porque link.exe não está instalado. Veja docs/analysis/G0-A00-START-2026-12-11.md. A A00 tem triagem documental e leitura estática parcial em docs/analysis/A00-P0-STATIC-REVIEW-2026-12-11.md, triagem P1 em docs/analysis/A00-P1-OSV-TRIAGE-2026-12-11.md, rastreamento parcial P2 em docs/analysis/A00-P2-CALLPATH-REVIEW-2026-12-11.md, comparação de patches P3 em docs/analysis/A00-P3-UPSTREAM-FIX-REVIEW-2026-12-11.md, inventário preliminar de licenças P4 em docs/analysis/A00-P4-LICENSE-METADATA-2026-12-11.md, perfis de dependência P5 em docs/analysis/A00-P5-LICENSE-PROFILE-REVIEW-2026-12-11.md, checagem pontual de arquivos P6 em docs/analysis/A00-P6-LICENSE-FILE-SPOTCHECK-2026-12-11.md, varredura nominal das fontes registry P7 em docs/analysis/A00-P7-LICENSE-FILE-INVENTORY-2026-12-11.md e checagem dos 88 membros locais P8 em docs/analysis/A00-P8-WORKSPACE-LICENSE-FILE-REVIEW-2026-12-11.md. A decisão, revisão completa e runtime de rede continuam pendentes.

## Estrutura futura (não criada)
```
crates/{mesh-protocol,mesh-identity,mesh-transport,mesh-discovery,mesh-policy,mesh-routing,mesh-platform,mesh-sdk,mesh-edge}
apps/{meshd,meshctl,mesh-atlas,mesh-desktop,mesh-mobile}
modules/{mesh-names,mesh-host,mesh-send,mesh-share,mesh-vpn,mesh-wallet,mesh-pay,mesh-ai,mesh-web,mesh-sync,mesh-chat,mesh-storage,mesh-compute}
adapters/{coolify,android,ios,openwrt,industrial}
tests/{interop,security,network,hardware,benchmarks}
```
Rust nativo obrigatório para código próprio. Integrações mínimas exigidas pelo SO por ADR; sites de terceiros em qualquer linguagem. O protocolo permanece aberto. Não adicionar rede pública, finanças reais ou controle de máquinas sem autorização e gates de segurança. Preservar histórico e evidências de cada construção.

