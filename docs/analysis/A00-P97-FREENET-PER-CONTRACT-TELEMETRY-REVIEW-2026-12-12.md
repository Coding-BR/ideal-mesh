# A00 P97 — IDs de contrato em agregados periódicos Freenet

## Escopo

Leitura estática de `freenet-core` `v0.2.176`, commit `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`, focada nos eventos periódicos `broadcast_payload_mix` e `outbound_message_mix`. Nenhum build, teste, tráfego de rede ou acesso ao collector foi realizado. P97 complementa P89/P96; não fecha o inventário de telemetria.

## Achado

- O catálogo `KNOWN_EVENT_TYPES` tem 79 posições, incluindo o agregador `other`; `PERIODIC_EVENT_TYPES` lista 13 eventos periódicos ([telemetry.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L549-L565), [catálogo](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L693-L776)). Nomes catalogados não equivalem a uma revisão completa dos produtores e dos esquemas transmitidos.
- `broadcast_payload_mix` envia arrays ranqueados por contrato, incluindo `top_contracts_by_full_state_bytes` (`contract`, `bytes`), `top_contracts_by_total_bytes` (`contract`, `sends`, `bytes`) e `top_contracts_by_not_efficient_bytes` (`contract`, `bytes`). O corpo também informa janela e contadores de atribuição; as listas são limitadas/rankeadas pelo produtor ([broadcast_payload_mix.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/node/network_bridge/broadcast_payload_mix.rs#L1510-L1605)).
- `outbound_message_mix` inclui `summary_differing_contracts`, lista com `contract`, `count` e `single_count`, além de totais de mensagens/bytes por classe de saída ([outbound_message_mix.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/node/network_bridge/outbound_message_mix.rs#L1436-L1622)).
- Ambos os eventos incluem o `peer_id` local no envelope e são emitidos por agregadores com janela nominal de um minuto ([emissão do payload mix](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/node/network_bridge/broadcast_payload_mix.rs#L1664-L1740), [emissão outbound](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/node/network_bridge/outbound_message_mix.rs#L1625-L1660)).
- Os dois agregadores são iniciados quando `telemetry.enabled` é verdadeiro e o nó não está marcado como ambiente de teste; não dependem das opções separadas de reference ping ou interface TX ([p2p_impl.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/node/p2p_impl.rs#L1017-L1025), [inicialização](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/node/p2p_impl.rs#L1078-L1092)). A configuração principal por padrão ligada durante alpha foi registrada em P95.

## Impacto e limites

Apesar do nome agregado, os relatórios permitem associar identidade do nó, IDs individuais de contratos, volumes de bytes/envios e contagens de divergência ao longo do tempo. Isso pode revelar quais contratos estão ativos, seus padrões de tráfego e diferenças de comportamento. Os campos específicos revisados contêm identificadores e contadores, não o conteúdo do contrato. Com o endpoint HTTP padrão descrito em P89, esses metadados também ficam legíveis no caminho de rede. Não foram verificados destino efetivo, filtros/amostragem externos, acesso, retenção ou uso no collector; não há conclusão sobre vulnerabilidade ou efeito no protocolo.

O catálogo enumera nomes e periodicidade, mas não prova cobertura de todos os produtores nem de todos os campos. O conjunto completo de payloads, gates por tipo, entrega externa e governança do collector permanece pendente.

## Aplicação ao Ideal Mesh

Manter exportação remota desativada por padrão. Antes de qualquer coleta, tratar IDs de contrato e métricas de atividade como metadados associados à identidade do nó; preferir agregação local ou agregação remota sem IDs individuais quando a atribuição por contrato não for requisito explícito. Se houver finalidade operacional que exija esses dados, documentar categoria, consentimento e retenção separadamente. P97 é recomendação de revisão, não implementação.

Sem mudança de arquitetura, nota, seleção ou snapshot. A matriz continua N/D e o gate A00 permanece PENDENTE.
