# A00 P106 — campos dos payloads da telemetria Freenet

- Agrupados os campos de conexão, operações de contrato, transferência, routing, lifecycle e snapshots no serializer do reporter principal fixado em `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`.
- Inventariados os 20 tipos standalone adicionais e suas relações com `peer_id` local, peers/contratos remotos, janelas, contagens e textos opcionais.
- Identificado `network_efficiency_v1` como bloco opcional dentro de `router_snapshot`, não como evento independente; `routing_decision` tem serializer mas comentário upstream diz que callsites atuais usam `tracing::debug!`.
- Distinguidos IDs/chaves/endereço de metadados agregados; nenhum corpo integral de contrato foi encontrado nos serializers revistos, mas `event_data` continua sem allowlist global.
- Atualizados README, changelog, P23, ficha Freenet e registros A00. Corrigido no P105 o nome da linha constante `crate::ring::FLAG_TELEMETRY_EVENT` para seu valor `broken_invariant_flagged`.
- Sem build, testes, collector, endpoint ou tráfego; sem mudança arquitetural, matriz N/D e gate A00 pendente.
