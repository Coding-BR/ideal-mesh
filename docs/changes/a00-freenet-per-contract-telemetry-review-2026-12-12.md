# A00 P97 — IDs de contrato em agregados periódicos Freenet

- Revisados estaticamente `broadcast_payload_mix` e `outbound_message_mix` no commit Freenet `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`.
- Registrados IDs individuais de contrato em listas de bytes/envios e em contagens de divergência, associados ao `peer_id` local em eventos por janela de aproximadamente um minuto.
- Delimitado o gate: ambos os agregadores dependem da telemetria principal e do ambiente não ser teste; o catálogo de 79 posições (incluindo `other`) e 13 tipos periódicos não fecha os esquemas/produtores completos.
- Atualizados ficha Freenet, candidatos, ETAPA-00, prontidão A00, README e changelog. Sem mudança de nota, arquitetura, dependência ou snapshot.
- Sem builds, testes, tráfego de rede ou acesso ao collector.
