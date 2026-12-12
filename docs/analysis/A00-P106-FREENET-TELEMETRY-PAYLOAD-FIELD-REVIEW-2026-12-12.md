# A00 P106 — campos dos payloads de telemetria Freenet

Data: 12/12/2026

## Escopo

Leitura estática dos serializers e produtores da telemetria principal Freenet no commit `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`. P105 catalogou os nomes; este relatório agrupa os campos de `event_data`, registra quais identificadores se relacionam e distingue o reporter principal do SDK OpenTelemetry. Nenhum build, teste, nó, endpoint, collector ou tráfego foi executado/consultado.

## Envelope e correlação

O reporter envia `timestamp`, `peer_id`, `transaction_id` e `event_type` como atributos OTLP; `event_data` vira o corpo JSON do registro. Nos eventos ligados ao nó, `peer_id` é a identidade pública local estável. As funções standalone sem variante `with_peer_id` deixam esse atributo vazio; os campos do payload continuam podendo identificar peers, contratos ou o próprio nó por inferência. O destino HTTP padrão e sua exposição em trânsito já foram registrados em P89.

## Eventos de operações e rede

O serializer `event_kind_to_json` cobre estes grupos de payload:

| Grupo | Campos e relações que aparecem nos serializers |
|---|---|
| Conexão e desconexão | Identidades textuais de peers, chaves públicas, `SocketAddr`/endereços, papéis de joiner/acceptor, iniciador, localização no ring, resultado/reason, duração, latência, quantidade de conexões e bytes. `connect_connected` inclui endereços e IDs do peer local e do conectado; requests incluem o joiner, alvo e, quando conhecido, peer que encaminhou. |
| PUT, GET, subscribe e update | IDs de transação/operação, chaves/IDs/instâncias de contrato, requester, target, sender, upstream/downstream e outros peers; resultados, razões, hops, retries, tempos, tamanhos e contagens. Alguns eventos de PUT/update incluem `state_hash`, hashes antes/depois e `state_size`. Em broadcast, `broadcast_to` pode carregar uma lista de peers. GET terminal pode incluir `key`, outcome, subop, tentativas, fragments, causa de abort e motivo de exaustão. Variantes reservadas de subscribe serializam somente `type: reserved`. |
| Transferências | `stream_id`, endereço remoto, `tx_id` opcional, direção/transporte, bytes, duração, throughput, congestion window, RTT, timeouts, pacotes enviados/perdidos e fallback. Transferências QUIC detalhadas acrescentam campos de congestionamento e estado do caminho; a escolha de `transfer_completed_large` depende de haver detalhe QUIC e do limiar no produtor. |
| Roteamento e timeout | Sucesso de rota contém localização do peer e do contrato, distância, latência até resposta, tamanho/tempo do payload. `routing_decision` serializa localização, estratégia e uma lista de candidatos com distância, seleção e previsões de falha/tempo/taxa; não inclui IDs desses candidatos nesse serializer. O comentário do tipo diz que os callsites atuais usam `tracing::debug!`, portanto a existência do serializer não prova envio OTLP em produção. Timeout inclui ID da transação, tipo de operação e peer alvo quando existe. |
| Ciclo de vida do nó | Versão, commit Git, estado dirty, arquitetura, sistema e versão do SO, papel gateway, encerramento gracioso, motivo, uptime e conexões totais. Com o `peer_id` do envelope, esses campos permitem compor uma impressão de versão/configuração por nó. |
| Sincronização de interesse | Chave/ID do contrato e chave/endereço do peer em pedidos e respostas de resync; confirmação inclui hash do estado. O evento standalone `interest_expired` também contém `contract` e a representação do peer remoto, mas usa envelope sem `peer_id` local explícito. |
| Snapshots de transporte e router | `transport_snapshot` carrega contagens e séries agregadas de transferência, congestionamento, RTT/perdas, NAT/QUIC, filas, handshakes e admission; P101 não encontrou IDs nem endereços de peers remotos nesse schema. `router_snapshot` inclui curvas/faixas de regressão, mapas por operação, ajustes de peer em contagem, gauges de FD/cache/compilação/contratos hospedados e contadores de execução de contrato. O bloco opcional `network_efficiency_v1` fica dentro desse evento: agrega filas/envios da telemetria, rollups shadow, contadores operacionais e admitidos/descartados por tipo; não é um nome de evento separado. |
| Interesse de contrato e invariantes | `subscription_root_detected` e `contract_directed_connect` carregam ID de contrato e localização/distância no ring; a conexão direcionada também inclui backoff. `subscription_renewal_outcome` leva contrato, resultado e texto de erro. `stranded_recovery` leva contrato, resultado e falha. `broken_invariant_flagged` leva contrato, tipo de invariante, detector, veredito, resultado e TTL de supressão. |

Não encontrei corpo integral do estado de contrato nesses serializers. Chaves/IDs, hashes, listas de peers, endereços e métricas ainda permitem inferir relações, atividade e resultados sem enviar o estado em si. Campos opcionais variam entre serialização como `null` e omissão condicional, conforme o ramo do serializer.

## Payloads standalone e periódicos

| Evento | Campos principais de `event_data` | Relação/limite observado |
|---|---|---|
| `resource_utilization` | RSS/limite, CPU acumulada, bytes acumulados, caminhos QUIC ativos e contadores agregados de falhas/incompatibilidade do armazenamento de secrets. | Associado ao `peer_id` local; sem conteúdo de segredo, ID de delegate ou nome de delegate nos campos revistos (P96). |
| `shadow_rtt_aggregate` | Peers ativos/recentes, inflação mediana de RTT (média, p50, máximo), janela e amostras. | Rollup por nó, atribuído ao peer local; sem lista de peers remotos no JSON. |
| `shadow_rate_demand` | Taxa de bytes enviados (média, mínimo, p50, máximo), conexões ativas, fila de broadcast (média/máximo), limites globais, janela e amostras. | Contadores agregados do nó, atribuídos ao peer local. |
| `shadow_outbound_class` | Taxas de `must_flow`, mensagens curtas e bulk (média, mínimo, p50, máximo), janela e amostras. | Classes fixas de mensagens e rollup por nó. |
| `shadow_reference_ping` | Alvo fixo DNS/IP:porta, RTT mínimo/recent median/inflação e distribuição, quantidade de amostras e janela. | Medição externa opt-in; o peer local associa o rollup a uma identidade estável (P99). |
| `shadow_iface_tx` | TX total, TX atribuído ao Freenet e diferença (`op_tx`), cada um com média/p50/máximo, mais janela e amostras. | Pode incluir tráfego de outras aplicações/interfaces do host; associado ao peer local (P100). |
| `broadcast_payload_mix` | Contadores por braço de payload, volume/bytes, razões e resultados de propagação, limites/descartes de atribuição e arrays ranqueados de contratos. | IDs individuais aparecem em listas top-N com bytes/envios; sem conteúdo do contrato nos campos revistos (P97). |
| `outbound_message_mix` | Totais e máximo por tipo de mensagem/stream, resumos por emissor/formato, contagens de comparações idênticas/diferentes/one-sided e lista `summary_differing_contracts`. | A lista leva `contract`, contagem total e single-entry; ligada ao peer local e janela de aproximadamente um minuto (P97). |
| `interest_heartbeat_cycle` | Peers enviados e digest agregado dos hashes de interesses atuais. | Atribuído ao peer local; o payload contém digest, não os IDs individuais dos contratos. |
| `subscription_health_snapshot` | Quantidade de contratos com interesses, entradas de interesse e expirações da varredura. | Contagem agregada sem IDs individuais; envelope standalone sem peer local explícito. |
| `interest_expired` | `contract` e `peer`. | Uma linha por relação expirada; limitações do envelope e do rate cap em P98. |
| `subscription_root_detected` | `contract`, posição do contrato, vizinhos e distância local. | Identificador de contrato sem peer local explícito no envelope. |
| `contract_directed_connect` | `contract`, posição, distância local e backoff em segundos. | Ação de roteamento associada a contrato; sem peer local explícito no envelope. |
| `subscription_renewal_outcome` | `contract`, `outcome` e `error`. | Texto de erro é carregado quando existe; ligado a contrato e tempo. |
| `stranded_recovery` | `contract`, `result` e `failure`. | Telemetria é emitida apenas para recuperações admitidas; o evento não adiciona peer local ao envelope. |
| `broken_invariant_flagged` | `contract`, invariante, detector, veredito, outcome e TTL de supressão. | Associado ao peer local por `send_standalone_event_with_peer_id`; emits new/restarted/escalated, não refresh. |
| `join_versions` | Versões de joiners por transporte em gateways e contagem de versões dos vizinhos; janela de uma hora. | Campos são buckets de versão, não IDs individuais; contagens de gateway abaixo de 5 aparecem como `<5`, enquanto buckets de vizinhos usam contagens numéricas. |
| `auto_update_state` | Estado disabled, falhas/lockout, cooldown/versão, hold reason, orçamento de download e falhas/gate de instalação. | Dados lidos pelo binário na inicialização, não pelo core; texto de versão/hold reason é limitado a 120 caracteres. `last_error` e caminhos locais são omitidos pelo produtor. |
| `quic_breaker_start` | Papel, regra, veredito, QUIC ligado/desligado, override e, condicionalmente, runs curtos, backoff, local da falha QUIC e veredito legado. | Snapshot uma vez por start, associado ao peer local; campo de local da falha é texto. |
| `native_setup_outcome` | Transação, chave pública do peer remoto, resultado e lado joiner/acceptor. | Associado também ao peer local no envelope; sem endereço de socket no corpo. |

`transfer_completed_large` não é um produtor standalone: usa o serializer de transferência com detalhes QUIC. `routing_decision` também tem schema, mas a nota de `EventKind` diz que os callsites atuais só registram a decisão no tracing de debug.

## Classificação e limites

- Identificadores diretos: `peer_id` local, chaves/endereço de peers remotos, IDs de transação, IDs/chaves de contrato e hashes de estado. Alguns aparecem no corpo; outros são atributos do envelope.
- Metadados de atividade: operações, resultados, falhas, latência, volume, tempos, versões do nó e distribuição de interesse/contratos. Séries agregadas continuam correlacionáveis quando associadas a `peer_id`.
- Campos de forma variável: listas de peers em broadcast, listas top-N por contrato, candidatos de roteamento, mapas por operação/versão e counters com nomes derivados de enums. Alguns têm limites explícitos; isto não constitui uma allowlist de campos para todo o reporter.
- Texto livre ou origem flexível merece validação separada: `reason`/`error`, motivo de atualização e local de panic aparecem em algumas variantes. O updater limita texto e exclui `last_error`; os outros produtores não foram verificados sob uma política uniforme de sanitização.
- O campo `event_data` é `serde_json::Value`; o catálogo de tipos não define nem impõe esquema de campos. P105 registra que nomes desconhecidos podem continuar a ser enviados e cair em `other` nos contadores.

O pipeline SDK OpenTelemetry continua separado: é opt-in, emite instrumentos/métricas e tem sua própria configuração de destino/autenticação, conforme P102. Este relatório não mistura seus instrumentos com os corpos JSON do reporter principal.

## Aplicação ao Ideal Mesh

Não ativar envio remoto por padrão. Se a A00 aprovar telemetria, definir esquema tipado e allowlist de campos por evento antes do envio; separar consentimento para medir localmente e exportar; preferir agregados sem IDs de contrato/peer quando a atribuição não for requisito; limitar e revisar erros/texto, listas e cardinalidade; e documentar destination, TLS, retenção, acesso e campos visíveis no dashboard. O envio de payload não deve depender de o nome ser encontrado somente depois, na linha de métrica `other`.

Esta leitura não verifica quais eventos chegam ao collector, filtros/sample efetivos, retenção, dashboards ou controle de acesso. Não há classificação de vulnerabilidade, nota ou decisão de adoção. A matriz permanece N/D, o gate A00 segue PENDENTE, sem mudança arquitetural; snapshot v0.9 mantido.

## Evidência fixada

- [Envelope OTLP e serializer por `EventKind`](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L1967-L2015) e [mapeamento de payloads](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L2153-L4085).
- [Transferências e detalhe QUIC](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L2987-L3127), [InterestSync/routing/router snapshot e NetworkEfficiency embutido](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L3961-L4090).
- [Atualização limitada por campo](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/bin/commands/auto_update.rs#L1648-L1727), [breaker QUIC](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/transport/quic/breaker.rs#L1959-L2014), [native setup](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/operations/connect/native.rs#L305-L322), [join versions](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/transport/join_versions.rs#L354-L377) e [broken invariant](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/ring/broken_invariants.rs#L177-L220).
- Relatórios complementares: [P89 — payloads representativos](A00-P89-FREENET-TELEMETRY-PAYLOAD-REVIEW-2026-12-11.md), [P96 — recursos](A00-P96-FREENET-RESOURCE-TELEMETRY-REVIEW-2026-12-12.md), [P97 — contratos em agregados](A00-P97-FREENET-PER-CONTRACT-TELEMETRY-REVIEW-2026-12-12.md), [P98 — expiração](A00-P98-FREENET-INTEREST-EXPIRATION-TELEMETRY-REVIEW-2026-12-12.md), [P99 — reference ping](A00-P99-FREENET-REFERENCE-PING-PRIVACY-REVIEW-2026-12-12.md), [P100 — TX do host](A00-P100-FREENET-INTERFACE-TRAFFIC-TELEMETRY-REVIEW-2026-12-12.md), [P101 — snapshot de transporte](A00-P101-FREENET-TRANSPORT-SNAPSHOT-TELEMETRY-REVIEW-2026-12-12.md), [P102 — SDK OTel](A00-P102-FREENET-OTEL-METRICS-EXPORTER-PRIVACY-REVIEW-2026-12-12.md), [P103 — collector](A00-P103-FREENET-TELEMETRY-COLLECTOR-STORAGE-EVIDENCE-2026-12-12.md), [P104 — dashboard](A00-P104-FREENET-DASHBOARD-DATA-ACCESS-RETENTION-2026-12-12.md) e [P105 — catálogo](A00-P105-FREENET-TELEMETRY-EVENT-CATALOG-COVERAGE-2026-12-12.md).
