# A00 P105 — catálogo e cobertura dos tipos de evento da telemetria Freenet

Data: 12/12/2026

## Escopo

Leitura estática do reporter principal Freenet no commit `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`. O foco é o catálogo usado pelos contadores de admissão, seus guardas de cobertura, os produtores standalone e os filtros que o próprio código descreve. Não houve build, execução, teste, leitura do collector implantado ou captura de tráfego.

## Conclusão

- `KNOWN_EVENT_TYPES` tem 79 posições fixas: 78 tipos e a linha terminal `other`. A ordem é append-only porque leitores indexam os contadores `network_efficiency_v1.tel_t` pela posição. Um tipo ausente cai em `other` e aumenta essa linha; isso mantém a cardinalidade do contador, mas não rejeita o evento.
- Os testes presentes no código verificam unicidade e posição final de `other`; comparam 56 nomes literais extraídos de `event_kind_to_string` e verificam separadamente as duas variantes de conclusão de transferência; e percorrem os `.rs` em `crates/core/src` para conferir chamadas standalone. O teste de standalone espera 20 chamadas literais e aceita a constante compartilhada `FLAG_TELEMETRY_EVENT` para nomes não literais. Esses testes foram apenas lidos, não executados.
- A API standalone recebe `event_type: &str`; a criação do envelope copia essa string e a admissão a usa para classificar prioridade. Não há validação contra `KNOWN_EVENT_TYPES` nesse caminho. Um tipo desconhecido ainda pode ser enviado e apenas cair na linha `other` do contador. Portanto, o catálogo serve à contabilidade de eventos, não é uma allowlist de transmissão nem um contrato dos campos de `event_data`.
- `PERIODIC_EVENT_TYPES` fixa 13 tipos que podem usar a prioridade periódica. A nota de projeto exclui emissões por operação, peer, contrato ou assinatura; `interest_expired`, apesar de partir de uma rotina periódica, continua operacional porque emite por interesse expirado.
- O código documenta filtros do collector e os replica no peer para `ignored` e `transfer_started`. Também documenta amostragem de `transfer_completed` em 5% dos peers, mantendo `transfer_completed_large` e `transfer_failed` sem essa amostragem. São comentários vinculados ao caminho `/etc/otelcol-contrib/config.yaml` em `nova`, não uma verificação da configuração atual implantada.

## Catálogo fixado

A lista abaixo reproduz as 79 posições de `KNOWN_EVENT_TYPES`; `other` é a última linha de contagem, não um tipo de payload definido:

```text
connect_start
connect_connected
connect_finished
connect_request_sent
connect_request_received
connect_response_sent
connect_response_received
connect_rejected
disconnect
put_request
put_success
put_failure
put_response_sent
put_broadcast_emitted
put_broadcast_received
get_request
get_success
get_not_found
get_failure
get_response_sent
get_forwarding_ack_sent
get_forwarding_ack_received
get_terminal
subscribe_request
subscribe_success
subscribe_not_found
subscribe_timeout
subscribe_response_sent
hosting_started
hosting_stopped
subscribe_reserved
unsubscribe_sent
unsubscribe_received
update_request
update_success
update_broadcast_emitted
update_broadcast_complete
update_broadcast_received
update_broadcast_applied
update_failure
update_broadcast_delivery_summary
transfer_started
transfer_completed
transfer_failed
route_success
route_success_untimed
route_failure
ignored
timeout
peer_startup
peer_shutdown
transport_snapshot
interest_resync_request_received
interest_resync_response_sent
interest_state_confirmed
routing_decision
router_snapshot
resource_utilization
shadow_rtt_aggregate
shadow_rate_demand
shadow_outbound_class
shadow_reference_ping
shadow_iface_tx
broadcast_payload_mix
outbound_message_mix
interest_heartbeat_cycle
subscription_health_snapshot
interest_expired
subscription_root_detected
contract_directed_connect
subscription_renewal_outcome
stranded_recovery
broken_invariant_flagged
join_versions
auto_update_state
quic_breaker_start
native_setup_outcome
transfer_completed_large
other
```

Na fonte, essa posição é a constante `crate::ring::FLAG_TELEMETRY_EVENT`; seu valor literal no commit auditado é `broken_invariant_flagged`.

Os 13 tipos listados como periódicos fixos são `transport_snapshot`, `resource_utilization`, `router_snapshot`, `shadow_rtt_aggregate`, `shadow_rate_demand`, `shadow_outbound_class`, `shadow_reference_ping`, `shadow_iface_tx`, `broadcast_payload_mix`, `outbound_message_mix`, `interest_heartbeat_cycle`, `subscription_health_snapshot` e `join_versions`.

O scanner de chamadas standalone cobre os três nomes de função encontrados (`send_standalone_event`, `send_standalone_event_with_peer_id` e o wrapper shadow depreciado). Os caminhos com chamadas observadas incluem `node/p2p_impl.rs`, `operations/subscribe/op_ctx_task.rs`, `node/network_bridge/`, `node/network_bridge/p2p_protoc/connection_lifecycle.rs`, `ring.rs`, `ring/interest.rs`, `ring/broken_invariants.rs` e os produtores em `transport/` para join versions, demanda shadow, RTT, interface TX e reference ping. O reporter também emite tipos no worker de telemetria. A checagem é textual, não análise sintática de Rust.

## Limites da evidência e impacto para a A00

Este resultado fecha o inventário de nomes do contador no commit auditado, não o inventário de dados transmitidos. O catálogo não descreve o esquema, os campos opcionais, valores de alta cardinalidade, identificadores, nem transformações aplicadas pelo collector ao `event_data` de cada tipo. A enumeração de nomes também não confirma se todos os eventos chegam ao armazenamento ou ao dashboard, nem se as regras comentadas continuam ativas.

Para o Ideal Mesh, manter telemetria remota desativada por padrão. Se for aprovada futuramente, a revisão deve exigir esquema versionado e allowlist de campos por evento; registrar IDs e relações identificáveis, frequência/limites, destino e transporte, amostragem/filtros, retenção, autorização e campos publicados na interface derivada. A lista de tipos deve ser validada no caminho de envio, em vez de servir apenas para métricas.

Próxima análise: P106 deve percorrer `event_data` de cada tipo e os produtores dinâmicos, catalogar campos e relações identificáveis, e manter a pipeline SDK OpenTelemetry separada da principal. A configuração real do collector e o deployment continuam fora do escopo sem acesso operacional.

Sem classificação de vulnerabilidade, pontuação ou decisão de adoção. A matriz permanece N/D, o gate A00 continua PENDENTE e não houve mudança arquitetural; o snapshot v0.9 permanece inalterado.

## Evidência fixada

- [Catálogo e contadores por tipo](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L693-L797).
- [Tipos periódicos e restrição de cadência](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L540-L566).
- [Construção/enfileiramento standalone sem checagem de allowlist](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L830-L890).
- [Amostragem documentada para transferências](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L645-L669).
- [Mapeamento das variantes `EventKind`](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L2033-L2152).
- [Guardas de cobertura no código de teste](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L8958-L9105).
- Relatórios relacionados: [P89 — payload representativo](A00-P89-FREENET-TELEMETRY-PAYLOAD-REVIEW-2026-12-11.md), [P103 — evidência histórica do collector](A00-P103-FREENET-TELEMETRY-COLLECTOR-STORAGE-EVIDENCE-2026-12-12.md) e [P104 — acesso e retenção do dashboard](A00-P104-FREENET-DASHBOARD-DATA-ACCESS-RETENTION-2026-12-12.md).
