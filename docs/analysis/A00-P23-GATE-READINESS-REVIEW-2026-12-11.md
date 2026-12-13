# A00 P23 — estado das saídas obrigatórias do gate

Data: 11/12/2026

Estado: conferência documental do repositório e das saídas definidas em `docs/audit/ETAPA-00.md`. Gate permanece PENDENTE; nenhum candidato recebe nota ou aprovação.

## Estado das entregas

| Saída A00 | Situação atual | Evidência / pendência |
|---|---|---|
| Governança local (G0) | Concluída no escopo declarado | `G0-A00-START` registra toolchain, formatação, testes da ferramenta de governança e validação de snapshots. Isso não é teste do runtime de rede. |
| Candidatos e SHAs de referência | Parcial | Existem inventário e revisões estáticas fixadas para FIPS, Freenet, rust-libp2p, Iroh, Veilid e PKARR. O inventário agora contém 22 projetos após P145. Reticulum tem intake e revisão estreita de stamps em rns-rs (P145/P146), não auditoria completa; Autonomi e prioridades P1/P2 também não têm cobertura equivalente. |
| Fichas por candidato | Parcial | Existem FICHA-FIPS.md, FICHA-RUST-LIBP2P.md, FICHA-FREENET.md e intake/revisão estática parcial FICHA-RETICULUM-RUST.md (P145/P146). A ficha FIPS cobre P53–P87, distribuição em P91–P94, inventário lexical `unsafe`/FFI P109 e recortes de Netlink/DNS/`rustables`/UDP/TUN/dependência `tun`/cleanup proxy NDP P110–P121; rust-libp2p tem leituras P32–P43, P88, P139–P144; Freenet tem leituras de update/telemetria P26/P89/P95–P108 e release P31/P90. Nenhuma fecha todos os perfis de dependência/licença, revisão integral de contratos `unsafe`, testes negativos, benchmarks, fallback e revisão humana. |
| Licenças, avisos e SBOM | Parcial | P217/P218 geram SBOMs reproduzíveis dos três perfis primários nativos Linux; P219 verifica os SHA-256 dos 899 archives de registry contra os lockfiles; P220 encontra 41 associações sem caminho convencional de licença/notice e seis declarações GPL/LGPL/WTFPL nesses casos. A lista do `libp2p` e de dez crates locais também não contém caminho convencional. Conteúdo, formatos de distribuição, compatibilidade jurídica, demais candidatos, targets e features continuam pendentes. |
| Segurança e limites de confiança | Parcial | P0–P23 registram caminhos selecionados; os relatórios posteriores ampliam segurança, identidade, filas, transportes e lifecycle do FIPS (P44, P53–P87), distribuição e proveniência de assets AUR/GitHub/NixOS/crates.io FIPS (P91–P94), inventário lexical `unsafe`/FFI (P109), socket Netlink próprio em recorte limitado (P110), potencial desalinhamento DNS ancillary com fail-open condicional (P111), invariante de lifetime pendente em `rustables::Batch` (P112), alinhamento/truncagem na recepção UDP Linux (P113), revisão SCM_RIGHTS (P114), EINTR nos sockets locais (P115), truncagem do dreno UDP conectado acima de 1.600 bytes e EINTR condicional (P116), potencial falta de alinhamento do cmsg UDP_GSO e descarte de lote por erro duro/EINTR no envio Linux (P117), herança local potencial do FD AF_PACKET e narrowing de MTU/buffer no transporte Ethernet (P118), herança condicional do FD TUN duplicado com `dup` no writer Linux (P119), cópia sem limite para `ifreq` no ramo público `raw_fd` da crate `tun` 0.8.14, fora do caminho TUN atual do Ideal Mesh (P120), e perda de tracking de proxy NDP após falha local de remoção com possível estado residual no kernel (P121); admission control do rust-libp2p (P88), anúncio e cotas do servidor Circuit Relay v2 (P139), payloads, precedência, métricas de recursos, IDs por contrato em agregados, relação contrato-peer em expirações, probes externos, métricas agregadas, ambas as pipelines, armazenamento histórico, acesso/retenção do dashboard, catálogo/campos, superfície WebSocket e inventário de deployment do dashboard Freenet (P89/P95–P108), e cadeia do updater Freenet (P90). Esquemas validados, retenção do JSONL e configuração do host/proxy, atualização, proveniência e fluxos de entrada permanecem incompletos por candidato. |
| Builds, testes negativos e interoperabilidade | Pendente | Não foram feitos para os candidatos. Os testes G0 exercitaram a ferramenta local de governança, não a rede. Antes de executar upstream, revisar scripts e preparar o laboratório descartável definido em ETAPA-00. |
| Benchmarks / ARM64 / hardware | Pendente | Nenhuma medição comparativa da rede foi executada; metas e hardware disponíveis ainda precisam ser registrados. |
| Atlas de dependências candidatas | Pendente | `architecture/atlas.html` visualiza snapshots da arquitetura planejada do produto; não é um grafo das dependências upstream propostas. |
| Matriz e pontuação | Em andamento, sem pontuação | A matriz tem N/D em todos os critérios, como exige a regra enquanto faltam evidências relevantes. |
| ADR de seleção com fallback | Pendente | ADR-0005 aprova o processo de auditoria, mas declara a seleção técnica pendente; ainda não há ADR de decisão de componente nem plano de fallback por decisão. |
| Registro consolidado de riscos e revisão humana | Parcial / pendente | Riscos estão nos relatórios individuais; a revisão de segurança/licenças por responsáveis humanos e critérios de aceite ainda não foram registrados. |

## Interpretação

O avanço documental melhorou o entendimento de mecanismos específicos, mas não fecha as saídas do gate. A revisão PKARR P17–P22 é de subsistema e não substitui a comparação de fundações de rede/serviços delimitada em ADR-0005. G0 local também não autoriza importar ou executar código externo.

Não atribuir notas por quantidade de relatórios. Manter N/D até haver evidência reproduzível para cada critério aplicável, fechar requisitos eliminatórios e obter revisão humana de segurança e licença. A aprovação A00 autoriza somente protótipo de laboratório.

## Próxima sequência

1. Completar fichas dos três comparadores primários definidos por ADR-0005: FIPS (rede), rust-libp2p (baseline de transporte) e Freenet (serviços), conservando os papéis distintos.
2. Para cada perfil exato, fechar origem/mantenedor/SHA, `unsafe`/FFI, superfície de atualização e telemetria, limites de confiança, dependências e licença/avisos; produzir SBOM reproduzível.
3. Revisar scripts de build e dependências antes de qualquer compilação externa. Só então planejar testes negativos, interoperabilidade, benchmarks e ARM64 em laboratório descartável; registrar explicitamente qualquer cenário não executado.
4. Integrar evidências no atlas de dependências, matriz, registro de riscos e proposta de ADR/fallback; manter revisão humana e aceite pendentes até serem realizados.

Nenhuma arquitetura, dependência ou código foi alterado nesta conferência. Não houve build, teste, benchmark ou pontuação.

## Atualização do estado — 12/12/2026 (P93)

As fichas comparativas agora existem para os três papéis primários, mas continuam parciais. A ficha FIPS foi ampliada até P87; P91 revisa assets GitHub/OpenWrt, P92 os gates e a fonte AUR, e P93 o flake NixOS: o guia genérico não fixa ref, mas as notas `v0.5.3` recomendam ref versionada e atualização do lock consumidor; o lock downstream não foi consultado. `doCheck = false` e a cobertura documentada não instala o flake. P92 também deixa uma janela condicional se a tag mudar entre o gate do commit e o hash pós-espera. P88 examina resource admission do rust-libp2p; P89 confirma que exemplos de telemetria Freenet contêm IDs de contratos/transações e endereços enviados ao endpoint HTTP padrão; P90 revisa a cadeia de assets e troca do updater sem encontrar bypass estático nos gates consultados. P89 não é inventário completo dos produtores/campos, P90 não valida runtime por plataforma, e P91–P93 não verificam releases/configurações reais. Isso não fecha as lacunas de dependências/avisos por perfil, SBOM reproduzível, testes negativos, interoperabilidade, benchmarks, critérios de aceite, revisão humana ou decisão com fallback; matriz segue N/D e o gate A00 continua PENDENTE.

## Atualização do estado — 12/12/2026 (P94)

P94 revisa o canal crates.io do FIPS `v0.5.3`: tags estáveis passam pelo job de checagem antes do publicador; pré-lançamentos e despacho manual não publicam. O script valida metadata, empacota o crate, verifica tamanho e executa testes da biblioteca a partir do pacote extraído. O run público da tag passou com sucesso no SHA auditado e o `.crate` de seu artefato Actions coincide em tamanho e SHA-256 com o archive servido pelo crates.io. O YAML não automatiza essa comparação para releases futuras. A configuração externa do ambiente/token e os logs detalhados do workflow não foram consultados. Não há vulnerabilidade confirmada; a matriz segue N/D, a decisão com fallback e revisão humana continuam pendentes, e o gate A00 permanece PENDENTE.

## Atualização do estado — 12/12/2026 (P95)

P95 revisa a precedência da opção principal de telemetria Freenet. O campo é `bool` com default `true`, mas o merge permite que `false` persistido no arquivo vença `true` explícito na CLI/env; no sentido inverso, `false` explícito também continua efetivo. O reporter principal não é criado quando o valor resolvido está desativado. Isso diverge do comentário sobre precedência da CLI, mas não demonstra coleta após opt-out. P89 segue parcial quanto ao inventário de produtores/campos. A matriz permanece N/D; revisão humana, decisão com fallback e demais itens do gate A00 continuam pendentes.

## Atualização do estado — 12/12/2026 (P96)

P96 amplia P89 para a telemetria periódica de recursos: `resource_utilization` identifica o nó por `peer_id` e inclui RSS/limite de memória, CPU acumulada, tráfego acumulado, caminhos QUIC ativos e contadores agregados de falhas/incompatibilidade relacionados à leitura e gravação de segredos. A amostra ocorre no primeiro ciclo de lote e aproximadamente a cada 60 s. O escopo revisado não inclui conteúdo de segredo ou identificador de delegate; retenção e acesso do coletor continuam desconhecidos. Isso melhora a classificação de dados, mas não fecha o inventário de 79 tipos/produtores nem o gate A00. Matriz permanece N/D.

## Atualização do estado — 12/12/2026 (P97)

P97 revisa dois agregados periódicos Freenet: `broadcast_payload_mix` lista IDs de contrato com bytes/envios, e `outbound_message_mix` lista IDs com contagens de divergência. Ambos associam os dados ao `peer_id` local e rodam em janelas de aproximadamente um minuto quando a telemetria principal está ligada fora de testes. O catálogo possui 79 posições (inclui `other`) e 13 eventos periódicos, mas isso não fecha produtores/esquemas nem governança do collector. A matriz continua N/D; inventário integral, revisão humana e demais saídas do gate A00 permanecem pendentes.

## Atualização do estado — 12/12/2026 (P98)

P98 identifica `interest_expired`, emitido por entrada expirada na varredura de interesses de 60 s. O evento associa contrato e peer no corpo sem `peer_id` local explícito e, por não ser um dos tipos periódicos fixos, permanece operacional sob o limite de 10 eventos/s. O snapshot de saúde da varredura contém contagens agregadas. A relação contrato-peer e a correlação possível por horário/origem ampliam a classificação de privacidade; o collector continua sem revisão. A matriz permanece N/D e o gate A00 continua PENDENTE.

## Atualização do estado — 12/12/2026 (P99)

P99 confirma que `shadow_reference_ping` é um opt-in separado, desligado por padrão, que envia consulta DNS UDP a `1.1.1.1:53` a cada segundo com o nome fixo `freenet.org`; rollups RTT de 30 s incluem o alvo e o `peer_id` local. O DNS externo observa IP de origem e horário. O merge atual força `true` persistido e não permite que `false` explícito via CLI/env o desligue. Comentários dizem que gateways de produção ligam a opção, mas a configuração efetivamente implantada não foi verificada. A matriz segue N/D e o gate A00 continua PENDENTE.

## Atualização do estado — 12/12/2026 (P100)

P100 revisa `shadow_iface_tx`: o opt-in mede TX em todas as interfaces Linux não-loopback, subtrai o contador do transporte Freenet e envia médias/p50/máximos por janela de 30 s associados ao `peer_id`. O sinal não identifica processo nem destino; interfaces virtuais podem duplicar contagem e o próprio upstream recomenda tratá-lo como limite superior em hosts com containers. `iface-tx-enabled` é `false` por padrão, mas `true` persistido vence `false` via CLI/env. Comentários de upstream mencionam gateways de produção, sem configuração implantada verificada. A matriz permanece N/D e o gate A00 continua PENDENTE.

## Atualização do estado — 12/12/2026 (P101)

P101 revisa o JSON efetivamente enviado por `transport_snapshot`. O evento atribui ao nó local via `peer_id` agregados de transferência/RTT, congestionamento, filas, traversal NAT, estado QUIC e distribuições de perdas/latência/taxa; padrão 30 s, `0` desativa e valores abaixo de 10 s são limitados a 10 s. O schema revisto não contém IDs de peers remotos nem endereços, e as amostras NAT são limitadas a oito rótulos/flags sem endereço; a identificação local e a alta dimensionalidade permitem correlação e inferência de atividade/condições de rede. P89 e P97/P98 continuam relevantes a outros produtores. Collector e deployment não verificados. Sem testes/build/tráfego; matriz N/D e gate A00 PENDENTE.

## Atualização do estado — 12/12/2026 (P102)

P102 revisa a pipeline SDK de métricas OTel separada do reporter principal. Ela é off por padrão, não embute endpoint remoto e permite `false` explícito sobre um `true` persistido. Quando ativada, envia pubkey/fingerprint locais e métricas agregadas de processo, transporte, ring, contratos e filas; os instrumentos próprios revistos não levam IDs remotos/endereços/IDs de contrato. O cliente bloqueia credenciais em HTTP remoto e desativa redirects/proxies, mas sem credenciais ainda aceita HTTP remoto, expondo as métricas e identidade em trânsito sem TLS. Auth `freenet` vincula assinatura a corpo/audience/timestamp, com replay e validação dependentes do collector não consultado. O guard trata `localhost` como loopback sem verificar resolução. Não altera a análise P89 da pipeline principal. Sem runtime; matriz N/D, collector/deployment e gate A00 pendentes.

## Atualização do estado — 12/12/2026 (P103)

P103 encontrou relatos públicos de gravação em `/mnt/media/freenet-telemetry/logs.jsonl` e rotação de arquivo em `nova`. A medição de 27/07/2026, majoritariamente v0.2.111, atribui cerca de 88,8 GB/dia à frota então reportada e modela 2,9 TB/dia a 10× sob o antigo limite de 10 eventos/s totais. No commit v0.2.176 fixado, 10/s limita eventos operacionais; os tipos periódicos fixos e `NetworkEfficiency` passam fora dele, e a reserva Shadow foi removida. A projeção antiga não é um teto atual verificado. Relato de uma rotação de 5 GB cobrindo janela de 30,6 h também não define retenção configurada. Acesso, exclusão, cópias, criptografia em repouso e deployment atual continuam sem prova; P102 não foi associado a esse coletor. Sem acesso ao endpoint, build, teste ou tráfego; matriz N/D e gate A00 PENDENTE.

## Atualização do estado — 12/12/2026 (P104)

P104 separa o JSONL bruto da cópia SQLite do dashboard. No commit de dashboard `a293c7d9f25a8121d118680a8eeb4697eb5d9322`, a tabela `events` guarda o evento JSON completo e o código define 24 h de retenção padrão; a justificativa registra volumes históricos superiores a 300 GB em 7 dias e 157 GB em 24 h. O dashboard público fornece uma interface de topologia/métricas e pesquisa por contrato; o servidor prevê WebSocket por reverse proxy e bind local padrão. Um guia de operação de março documenta permissão `0640` e leitura SSH/grupo no arquivo bruto, mas não confirma ACL atual. As fontes divergem sobre retenção do JSONL, e configuração do proxy/deployment permanece fora de vista. Nenhuma chamada ao host/collector; gate A00 PENDENTE.

## Atualização do estado — 12/12/2026 (P105)

P105 fecha o inventário de nomes no reporter principal Freenet fixado: 79 posições no catálogo, com `other` terminal; os testes presentes no código pretendem cobrir nomes `EventKind`, chamadas standalone e periodicidade. São guardas estáticas não executadas. O nome desconhecido ainda pode ser transmitido, pois `other` registra a lacuna em contador sem validar ou bloquear o evento. Os esquemas de `event_data`, filtros/transformações efetivos do collector e deployment seguem pendentes. Sem build, teste, endpoint ou tráfego; matriz N/D e gate A00 PENDENTE.

## Atualização do estado — 12/12/2026 (P106)

P106 organiza os campos dos serializers e produtores standalone: eventos de operações carregam identificadores de contrato/transação e, conforme o ramo, peers/endereço, hashes e resultados; snapshots/rollups ligam métricas do nó a `peer_id`; agregados de contrato trazem IDs individuais. `network_efficiency_v1` é bloco opcional de `router_snapshot`. O mapeamento não impõe esquema no envio nem verifica collector/deployment. Sem build, teste, endpoint ou tráfego; matriz N/D e gate A00 PENDENTE.

P107 detalha a superfície do dashboard Freenet no código fixado: eventos são projetados, mas a conexão WebSocket envia histórico e estado de contratos/propagação que preservam IDs correlacionáveis a toda conexão aceita. O filtro de tipos não remove campos identificadores e filtros no navegador são posteriores ao envio. A matriz de contrato-peer usa IDs canônicos de reporter Freenet, distintos dos pseudônimos por IP nos eventos visuais. Proxy/deployment real continuam sem prova; a UI não demonstra acesso direto ao SQLite ou ao JSONL bruto. Isso complementa P104–P106, sem fechar retenção, autorização ou a fronteira implantada. Matriz N/D e gate A00 PENDENTE.

P108 não encontrou configuração de proxy/deployment na árvore pública completa do dashboard no SHA auditado; o único workflow é CI de teste e sintaxe. Esse limite da fonte não prova que controles externos estejam ausentes. A instalação efetiva, autorização, reverse proxy e TLS continuam fora de verificação; matriz N/D e gate A00 PENDENTE.

## Atualização do estado — 12/12/2026 (P109)

P109 indexa lexicalmente 273 linhas `unsafe`/FFI em 37 arquivos Rust de `src` no FIPS v0.5.3 fixado, e separa 10 linhas adicionais de benchmark/exemplo. A busca inclui testes e fontes de outros alvos, não identifica o subconjunto Linux efetivamente ativo e não valida contratos. P55–P58 mantêm seus achados limitados; nenhuma vulnerabilidade nova foi confirmada. A ficha passa a ter um inventário de superfícies, mas a revisão de invariantes próprias/transitivas continua pendente. Sem build, testes ou execução; matriz N/D e gate A00 PENDENTE.

## Atualização do estado — 12/12/2026 (P110)

P110 revisa os nove usos `unsafe` no caminho próprio de socket Netlink do gateway: tamanhos/vidas úteis de ponteiros, ownership do FD, limites do batch e truncagem antes do parser do ACK. Não foi identificada discrepância de memória nesse recorte estático. O cleanup por `rustables`, o risco condicional P57 e as demais superfícies seguem pendentes; sem syscall, build ou teste. Matriz N/D e gate A00 PENDENTE.

## Atualização do estado — 12/12/2026 (P111)

P111 encontra no parser DNS de `IPV6_PKTINFO` um buffer de controle `[u8; 128]` sem alinhamento explícito antes de `CMSG_FIRSTHDR`/`&*cmsghdr`, criando potencial UB se a variável local estiver desalinhada. Não houve medição do endereço nem reprodução. `MSG_CTRUNC` não é examinado e ausência do índice cai no fail-open do filtro de interface mesh; o perfil ativa apenas PKTINFO no caminho verificado e não foi demonstrado gatilho atual para truncagem. Sem build/testes/tráfego; matriz N/D e gate A00 PENDENTE.

## Atualização do estado — 12/12/2026 (P112)

P112 confirma que cleanup do FIPS chama `rustables::Batch::send`, enquanto rebuild serializa um batch e usa o socket próprio revisto em P110. O writer guarda referência mutável `'static` ao `Vec` boxed; `finalize` move o buffer e a ordem declarada também libera o dono antes do campo writer. A obrigação de soundness/liveness não foi validada em runtime e não prova UB; P57/alinhamento segue distinto. Sem build/testes/Miri; matriz N/D e gate A00 PENDENTE.

## Atualização do estado — 12/12/2026 (P113)

P113 encontra outro buffer ancillary `[u8; CMSG_BUF_SIZE]` sem alinhamento expresso antes de interpretar `cmsghdr`, em `recvmmsg` Linux. O código não consulta `MSG_TRUNC` nem `MSG_CTRUNC`; um prefixo copiado pode ser encaminhado, onde comprimento FMP e AEAD fazem validações adicionais. Socket novo reserva espaço para um cmsg e só habilita `SO_RXQ_OVFL`; adoção preserva opções anteriores e não foi testada. Sem build/testes/tráfego; gate A00 PENDENTE.

## Atualização do estado — 12/12/2026 (P114)

P114 fecha o recorte IPC priorizado por P109: o buffer SCM_RIGHTS tem alinhamento explícito; recvmsg usa CLOEXEC no Linux, percorre os cabeçalhos e converte descritores em OwnedFd; MSG_CTRUNC retorna erro e fecha o que chegou. Nenhuma falha Linux foi confirmada. MSG_TRUNC não é exposto ao accept SOCK_SEQPACKET e fica como endurecimento local sem caminho remoto observado. Sem build/testes/Miri; matriz N/D e gate A00 PENDENTE.

## Atualização do estado — 12/12/2026 (P115)

P115 revisa os wrappers de socket local FIPS: recv/send/sendmsg do daemon não repetem EINTR, e os callers podem encerrar fluxo/listener, parar o writer ou perder um handoff. Alguns wrappers cliente repetem o errno. Efeito condicional a syscall interrompido localmente; sem injeção de sinal ou origem remota demonstrada. Matriz N/D e gate A00 PENDENTE.

## Atualização do estado — 12/12/2026 (P116)

P116 revisa o dreno UDP conectado Linux do FIPS: recvmmsg sem retry EINTR pode encerrar o worker por peer; buffer fixo de 1.600 bytes não acompanha MTU configurável maior. O parser FMP rejeita comprimentos divergentes; sem bypass ou falha de memória confirmados. Gate A00 PENDENTE.

## Atualização do estado — 12/12/2026 (P117)

P117 revisa o caminho FFI de envio UDP_GSO/`sendmmsg` do worker Linux. O storage ancillary não declara alinhamento para `cmsghdr`, então UB é possível se o endereço efetivo estiver desalinhado; não houve medição ou reprodução. EINTR/erro duro pode descartar o restante do grupo e grupos seguintes, embora o worker siga ativo; envios parciais de `sendmmsg` são retomados corretamente. Matriz N/D, revisão humana e gate A00 continuam pendentes.

## Atualização do estado — 12/12/2026 (P118)


## Atualização do estado — 12/12/2026 (P119)

P119 revisa a duplicação própria do FD TUN Linux: `dup` deixa `FD_CLOEXEC` desligado no novo descritor, que pode ser herdado por subprocesso enquanto o writer está ativo e dá acesso à fila de pacotes. `File::from_raw_fd` assume corretamente a posse do duplicado; não foi encontrado defeito de ownership ou memória no recorte. A abertura/ioctl internos da crate `tun` permanecem fora do escopo. Sem filho observado ou gatilho remoto demonstrado; matriz N/D e gate A00 PENDENTE.

## Atualização do estado — 12/12/2026 (P120)

P120 fixa a fronteira dependente em `tun` 0.8.14 pelo lockfile: o caminho usado pelo FIPS valida nome e cria TUN/control FDs com CLOEXEC. Fora dele, a API pública `raw_fd` aceita nome arbitrário; `request()` copia `tun_name.len()` para `ifreq` sem limite, com potencial escrita fora do objeto quando excessivo. A configuração atual do Ideal Mesh não usa `raw_fd`, então não foi demonstrada reachability pelo aplicativo. Sem reprodução; matriz N/D e gate A00 PENDENTE.

## Atualização do estado — 12/12/2026 (P121)

P121 encontra perda de tracking no gateway Linux: `remove_proxy_ndp` retira o endereço da lista antes de classificar um retorno não zero do `ip neigh del`. O evento de mapping é consumido uma vez; o handler registra o erro, e `cleanup()` no shutdown revisita somente a lista restante. Uma falha local que deixe a entrada no kernel pode manter anúncio proxy NDP de endereço sem mapping. Não foi observado estado de kernel nem efeito remoto; matriz N/D e gate A00 PENDENTE.

## Atualização do estado — 12/12/2026 (P122)

P122 complementa o lifecycle de rede do gateway Linux: erro ao remover a rota local zera `route_added`, e o próximo start aceita “File exists” sem rastrear a rota. Se ela persistir enquanto a tabela NAT é removida, tráfego do pool pode chegar à pilha local; firewall e serviços efetivos não foram examinados. Isso não comprova exposição ou bypass. Sem build, testes ou tráfego; matriz N/D, revisão humana e gate A00 seguem pendentes. [Relatório P122](A00-P122-FIPS-LINUX-GATEWAY-LOCAL-ROUTE-CLEANUP-REVIEW-2026-12-12.md).

## Atualização do estado — 12/12/2026 (P123)

P123 segue o lado de criação proxy NDP: falha da operação é logada sem retry; uma reconsulta do mesmo mapping não emite `MappingCreated`, enquanto o retry de NAT é independente e não reaplica NDP. O DNS não aguarda confirmação de NDP. Disponibilidade fica condicionada à topologia e a falha local; sem tráfego ou exploração demonstrados. Matriz N/D, revisão humana e gate A00 seguem pendentes. [Relatório P123](A00-P123-FIPS-GATEWAY-PROXY-NDP-ADD-RETRY-REVIEW-2026-12-12.md).

## Atualização do estado — 12/12/2026 (P124)

P124 revisa o listener DNS do gateway: `serve` só chama `recv_from` novamente depois que `respond` termina, e a espera por resposta upstream tem deadline de 5 s. A task que atende DNS pode atrasar queries subsequentes enquanto aguarda upstream lento; não bloqueia as demais tasks do runtime. O efeito depende de cliente alcançar o listener/encaminhador. Testes-fonte não medem contenção com duas queries e upstream atrasado; script de integração cobre uma resposta `SERVFAIL` quando o daemon está parado. Sem execução; matriz N/D, revisão humana e gate A00 continuam pendentes. [Relatório P124](A00-P124-FIPS-GATEWAY-DNS-HEAD-OF-LINE-REVIEW-2026-12-12.md).

## Atualização do estado — 12/12/2026 (P125)

P125 encontra uma segunda espera serial no caminho DNS: eventos de mapping usam canal limitado de 64 e o handler aguarda espaço antes de responder. O loop consumidor processa cada evento e espera o comando `ip` de proxy NDP, sem timeout local visível no recorte; backlog pode propagar atraso ao DNS se a fila saturar. Efeito condicional a consumidor/subprocesso lento, sem fila cheia ou travamento reproduzidos. Outras tasks Tokio podem executar durante o `await`. Sem build, teste ou comando; matriz N/D e gate A00 seguem pendentes. [Relatório P125](A00-P125-FIPS-GATEWAY-MAPPING-EVENT-BACKPRESSURE-REVIEW-2026-12-12.md).

## Atualização do estado — 12/12/2026 (P126)

P126 nota que o loop principal espera o comando `ip` antes de voltar a selecionar SIGTERM/SIGINT, término do worker NAT ou encerramento DNS. Cleanup ocorre depois da saída desse loop. systemd configura 15 s e o init OpenWrt 3 s para parada forçada; não foi verificado comportamento real do subprocesso nesses prazos. Risco condicional de cleanup atrasado/omitido, sem regra residual demonstrada. Teste de gateway revisado cobre parada normal, não `ip` pendente. Sem execução; matriz N/D e gate A00 seguem pendentes. [Relatório P126](A00-P126-FIPS-GATEWAY-SHUTDOWN-DURING-IP-COMMAND-REVIEW-2026-12-12.md).

## Atualização do estado — 12/12/2026 (P127)

P127 verifica o timeout NAT de 10 s: timeout/desconexão em `NatDriver::shutdown` retorna `Ok(())`; erro confirmado vira warning sem alterar exit code. O binário sempre emite “shutdown complete”. Testes de worker cobrem erro/limite, mas não a semântica de log/exit do binário. O comentário prevê substituição da tabela no próximo start, mas uma parada sem restart não confirma remoção. Sem estado do kernel, tráfego ou runtime; não se afirma regra residual ou exposição. Gate A00 segue pendente. [Relatório P127](A00-P127-FIPS-GATEWAY-NAT-CLEANUP-TIMEOUT-REVIEW-2026-12-12.md).

## Atualização do estado — 12/12/2026 (P128)

P128 confirma que `NatDriver` usa canal Crossbeam unbounded e drena os comandos pendentes num `Vec` antes de aplicar um rebuild. O worker pode esperar segundos pelo kernel; `MAPPING_CEILING=1000` limita mappings atuais, não a quantidade histórica de eventos durante churn. Se a produção superar o worker, backlog e memória podem crescer, e Stop usa a mesma fila; taxa/throughput não foram medidos. Teste-fonte cobre nove comandos no batching, não crescimento contínuo. Sem execução; matriz N/D e gate A00 pendentes. [Relatório P128](A00-P128-FIPS-GATEWAY-NAT-COMMAND-BACKLOG-REVIEW-2026-12-12.md).

## Atualização do estado — 12/12/2026 (P129)

P129 confirma que erro de leitura proc/Netlink e erro da task `spawn_blocking` viram snapshot sem sessões, sem conservar a última amostra. O pool usa zero para todos os mappings; sem consulta DNS que renove mapping já usado, uma falha que dure TTL + grace pode levar à remoção NAT de fluxo ainda ativo. A evidência fica não confiável após três ticks, mas isso não suspende a contagem zero; proc só tenta Netlink em `NotFound`. Cenário não reproduzido, teste-fonte não cobre fluxo ativo durante falha sustentada; matriz N/D e gate A00 pendentes. [Relatório P129](A00-P129-FIPS-GATEWAY-CONNTRACK-READ-FAILURE-REVIEW-2026-12-12.md).

## Atualização do estado — 12/12/2026 (P130)

P130 confirma que o tick periódico a cada 10 s lê `/proc/net/nf_conntrack` inteiro e percorre todas as linhas; sem proc, envia dump Netlink de toda a tabela IPv6. O parser guarda destinos e bindings, sem filtro para os VIPs do pool, limite de bytes/entradas ou deadline global. `spawn_blocking` preserva o thread do resolver, mas o tick aguarda o snapshot. O teto do kernel e custo real não foram verificados; sem benchmark/testes; matriz N/D e gate A00 pendentes. [Relatório P130](A00-P130-FIPS-GATEWAY-CONNTRACK-SNAPSHOT-COST-REVIEW-2026-12-12.md).

## Atualização do estado — 12/12/2026 (P131)

P131 observa que o watch de shutdown não cancela o branch atual do tick: a task espera leitura conntrack e possível gravação de estado, e só depois verifica a parada. O processo principal faz `tick_task.await` antes de salvar o estado final e chamar cleanup de proxy NDP/NAT. Se esse await ultrapassar o prazo externo, cleanup pode não começar; a duração real não foi medida. Sem teste, serviço ou kernel; matriz N/D e gate A00 pendentes. [Relatório P131](A00-P131-FIPS-GATEWAY-SHUTDOWN-WAITS-FOR-CONNTRACK-REVIEW-2026-12-12.md).

## Atualização do estado — 12/12/2026 (P132)

P132 encontra a sondagem de fonte conntrack e três snapshots de aquecimento após criação da tabela NAT e rota, mas antes da primeira seleção de SIGTERM/SIGINT no loop principal. São até quatro leituras integrais e um save síncrono de estado nessa janela. Se uma parada recebida nela exceder o timeout do pacote, SIGKILL pode ocorrer antes de `net_setup.cleanup()` e `nat_driver.shutdown()`. Prazo/estado de kernel não foram observados; sem reprodução, matriz N/D e gate A00 pendentes. [Relatório P132](A00-P132-FIPS-GATEWAY-STARTUP-CONNTRACK-SIGNAL-REVIEW-2026-12-12.md).

## Atualização do estado — 12/12/2026 (P133)

P133 encontra uma nova espera após o shutdown normal alcançar a limpeza: cada remoção proxy NDP aguarda `ip` serialmente, a rota vem depois, e só então o gateway chama Stop NAT com timeout de worker de 10 s. Se o tempo agregado exceder o prazo externo restante, o processo pode ser encerrado antes de iniciar o cleanup da tabela; tempos e estado residual não foram observados. P126/P131 cobrem waits anteriores, P127 a confirmação NAT já iniciada. Sem build/testes, matriz N/D e gate A00 pendentes. [Relatório P133](A00-P133-FIPS-GATEWAY-SEQUENTIAL-NETWORK-CLEANUP-DEADLINE-REVIEW-2026-12-12.md).

## Atualização do estado — 12/12/2026 (P134)

P134 encontra dois caminhos de erro após criar o manager NAT: falha de port-forwards e falha ao adicionar rota. Ambos tentam remover a tabela e ignoram o `Result`; se o rollback também falhar, o processo sai com código 1 sem registrar essa falha secundária nem confirmar o estado. O próximo start pode executar rebuild, mas recuperação não foi verificada. Sem build/testes, matriz N/D e gate A00 pendentes. [Relatório P134](A00-P134-FIPS-GATEWAY-STARTUP-NAT-ROLLBACK-ERROR-REVIEW-2026-12-12.md).

## Atualização do estado — 12/12/2026 (P135)

P135 identifica falha local de criação da thread NAT depois da instalação de tabela/rota. A tabela e o receiver de comandos estão na closure consumida por `Builder::spawn`; em erro, a closure é descartada. O gateway recebe o fim de `nat_exit`, mas o Stop de shutdown não pode ser enviado, então `NatDriver::shutdown` retorna `WorkerStopped` antes do cleanup explícito. A tabela pode permanecer até start posterior bem-sucedido; nenhum estado do kernel foi observado. Sem build/testes, matriz N/D e gate A00 pendentes. [Relatório P135](A00-P135-FIPS-GATEWAY-NAT-WORKER-STARTUP-CLEANUP-REVIEW-2026-12-12.md).

## Atualização do estado — 12/12/2026 (P136)

P136 analisa panic depois que o worker NAT inicia: table.apply pode desenrolar antes dos branches de Stop/cleanup; a saída fecha nat_exit e é observada pelo gateway, mas o shutdown não consegue enviar Stop ao receiver descartado. O teste-fonte usa FakeTable e não afirma cleanup. Não foi localizado gatilho de panic no NatManager de produção nem observado estado do kernel. Sem build/testes, matriz N/D e gate A00 pendentes. [Relatório P136](A00-P136-FIPS-GATEWAY-NAT-WORKER-PANIC-CLEANUP-REVIEW-2026-12-12.md).

## Atualização do estado — 12/12/2026 (P137)

P137 revisa as unidades systemd/Debian: fips e fips-gateway omitem User/Group e CapabilityBoundingSet; pelo padrão systemd rodam como root e o unit não reduz o conjunto de capabilities. Há hardening parcial (PrivateTmp, ProtectHome e ProtectKernelModules), enquanto ProtectKernelTunables fica desativado. Os comentários documentam TUN/raw para o daemon e CAP_NET_ADMIN para o gateway; nenhum teste de instalação ou exploração foi realizado. A consequência de comprometimento é potencial e condicional. Matriz N/D e gate A00 pendentes. [Relatório P137](A00-P137-FIPS-SYSTEMD-DAEMON-PRIVILEGE-REVIEW-2026-12-12.md).

## Atualização do estado — 12/12/2026 (P138)

P138 mapeia CAP_NET_ADMIN para TUN e operações NAT/conntrack/rota, CAP_NET_RAW para Ethernet AF_PACKET e alternativa por grupo/capabilities documentada para BLE. O socket compartilhado em /run/fips, configurado root:fips 0750, a gestão de permissões do diretório e a chave 0600 em /etc/fips também condicionam uma troca de identidade. O conjunto mínimo não foi estabelecido nem executado; nenhuma conta não-root foi validada. Matriz N/D e gate A00 pendentes. [Relatório P138](A00-P138-FIPS-LINUX-PRIVILEGE-DEPENDENCY-MATRIX-2026-12-12.md).

## Atualização do estado — 12/12/2026 (P139)

P139 revisa o servidor Circuit Relay v2 do rust-libp2p v0.57.1: feature e composição são opcionais, mas o comportamento autoanuncia HOP ao receber endereço externo confirmado. Configurações padrão limitam reservas/circuitos; os dois tetos por peer usam comparação `>` pré-inserção e admitem N+1, enquanto os limites globais permanecem ativos. Não houve build, teste ou tráfego; o teste de recusa encontrado cobre cota global, não as fronteiras por peer. Matriz segue N/D, ficha parcial e gate A00 PENDENTE. [Relatório P139](A00-P139-RUST-LIBP2P-CIRCUIT-RELAY-ADMISSION-REVIEW-2026-12-12.md).

## Atualização do estado — 12/12/2026 (P140)

P140 revisa a admissão de providers Kademlia no rust-libp2p v0.57.1: `max_provided_keys` conta entradas remotas e locais apesar da documentação do campo; a limpeza remota expirada é lazy; e uma lista por chave cheia pode fazer `start_providing` retornar Ok sem persistir o provider local para republicação. O limite de valor também rejeita exatamente o tamanho configurado. Leitura estática, sem build/testes/tráfego; matriz N/D, ficha parcial e gate A00 PENDENTE. [Relatório P140](A00-P140-RUST-LIBP2P-KADEMLIA-PROVIDER-STORE-ADMISSION-REVIEW-2026-12-12.md).

## Atualização do estado — 12/12/2026 (P141)

P141 revisa a confirmação de `PUT_VALUE` no rust-libp2p v0.57.1: em `FilterBoth`, o evento de validação não controla a resposta; o teste-fonte exige sucesso de quorum ainda que todos os receptores descartem os registros. Um `publisher` alegado igual ao Peer ID local também retorna antes da filtragem e recebe ACK. O resultado `Ok` de `put_record` não comprova aceite ou persistência pela aplicação. Leitura estática, sem build/testes/tráfego; matriz N/D, ficha parcial e gate A00 PENDENTE. [Relatório P141](A00-P141-RUST-LIBP2P-KADEMLIA-PUT-RECORD-ACK-SEMANTICS-REVIEW-2026-12-12.md).

## Atualização do estado — 12/12/2026 (P142)

P142 revisa respostas `GET_VALUE` no rust-libp2p v0.57.1: o parser preserva `Record.key` e o handler pode emitir `FoundRecord` sem compará-la à chave da consulta. A API expõe o registro completo, portanto o consumidor pode rejeitá-lo; o risco depende de assumir correspondência sem verificar chave e conteúdo. Leitura estática, sem build/testes/tráfego; matriz N/D, ficha parcial e gate A00 PENDENTE. [Relatório P142](A00-P142-RUST-LIBP2P-KADEMLIA-GET-VALUE-KEY-BINDING-REVIEW-2026-12-12.md).

## Atualização do estado — 12/12/2026 (P143)

P143 encontra truncamento na conversão de TTL Kademlia: um prazo positivo restante abaixo de um segundo vira `0` no encoder, e o decoder mapeia `0` para `expires: None`. O efeito no armazenamento remoto depende do TTL local do receptor, e o uso subsegundo no Ideal Mesh não foi confirmado. Revisão estática, sem build/testes/tráfego; matriz N/D, ficha parcial e gate A00 PENDENTE. [Relatório P143](A00-P143-RUST-LIBP2P-KADEMLIA-SUBSECOND-TTL-REVIEW-2026-12-12.md).

## Atualização do estado — 12/12/2026 (P144)

P144 revisa a validação de pedidos `PUT_VALUE`: o decoder da requisição substitui `record` ausente por valor default vazio e ignora `message.key`; a resposta, em contraste, rejeita campo `record` ausente. O encoder gera as duas chaves a partir de `Record.key`. Com MemoryStore default, um pedido sem `record` pode ocupar uma vaga para registro vazio se houver capacidade. Achado de validação de protocolo, sem bypass demonstrado; Ideal Mesh ainda não integra libp2p. Leitura estática, sem build/testes/tráfego; matriz N/D, ficha parcial e gate A00 PENDENTE. [Relatório P144](A00-P144-RUST-LIBP2P-KADEMLIA-PUT-VALUE-REQUEST-VALIDATION-REVIEW-2026-12-12.md).

## Atualização do estado — 12/12/2026 (P145)

P145 fixa quatro fontes Rust relacionadas ao Reticulum. O inventário passa de 19 para 22 projetos: entram rsReticulum, Beechat Reticulum-rs e rns-rs; Rusticulum/jrl290 é reclassificado como referência P2 porque seu README diz que não é alternativa para uso externo. A ficha é intake documental parcial: não cobre revisão de código, licença, segurança ou interoperabilidade. Três projetos declaram Reticulum License e um declara MIT; proveniência/compatibilidade exigem avaliação humana, sem conclusão jurídica. Nenhuma nota muda e o gate A00 permanece PENDENTE. [Relatório P145](A00-P145-RETICULUM-RUST-CANDIDATE-INTAKE-2026-12-12.md), [ficha](../audit/FICHA-RETICULUM-RUST.md).

## Atualização do estado — 12/12/2026 (P146)

P146 compara estaticamente o rns-rs `61d35c4` com o tag Reticulum 1.6.2 apontado ao commit `88bbf939`. O ref/tag e o commit foram conferidos, mas a assinatura SSH não pôde ser validada sem `allowedSignersFile`. O port permite `enforce_stamps = no` desativar verificações de proof-of-work em anúncios, pedidos de rota e links; upstream mantém enforcement por padrão e `no` não o desliga. O projeto documenta a divergência como escolha de compatibilidade com peers antigos. É redução condicionada de uma barreira anti-abuso, sem bypass de autenticação demonstrado. Sem execução, teste ou interop; notas N/D e gate A00 PENDENTE. [Relatório P146](A00-P146-RNS-RS-STAMP-ENFORCEMENT-DIVERGENCE-REVIEW-2026-12-12.md).
