# A00 P273 — observabilidade das recusas do limiter FIPS de `msg1`

Data: 14/12/2026.

## Objetivo, escopo e critérios

Continuar P271/P272 verificando como o operador distingue `msg1` recusado por taxa (`RateLimit`) de `msg1` recusado pelo teto compartilhado (`PendingLimit`), em particular enquanto heartbeats mantêm liveness. Escopo: ramo de recusa, contadores `HandshakeStats`, snapshot `show_metrics` e logs. Critérios: identificar a saída imediata do handler, verificar se a recusa entra em contador exportado e determinar em qual nível de log aparece. Risco avaliado: o peer parecer vivo enquanto o rekey não progride e o motivo da recusa não aparecer no contador que o operador consulta.

## Revisão fixada

FIPS `master`, SHA `10c95bf451af0ee4115f55a8a126242eec0b91aa`, revalidado. Inspeção estática do código e dos testes-fonte; não executei testes, build, benchmark nem tráfego. Nenhum programa upstream foi executado.

## Evidência

1. O limiter retorna razões distintas, serializadas como `rate_limit` e `pending_limit`. O ramo `Err(reason)` em `handle_msg1` as escreve no campo estruturado `refused_by`, junto de `transport_id` e `remote_addr`, em um evento `debug!`, e retorna imediatamente. Nesse ramo não há chamada a `stats_mut().record_reject(...)` nem a `MetricsRegistry`; o `msg1` não segue à máquina de rekey. A razão fica distinguível em logs somente quando o filtro coleta DEBUG. ([razões estáveis](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/node/rate_limit.rs#L229-L268), [log DEBUG e retorno](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/handlers/handshake.rs#L516-L529))

2. `HandshakeStats` e `HandshakeStatsSnapshot` enumeram os contadores de rejeição publicados para handshakes, mas não têm campo `rate_limit` ou `pending_limit`. Como o ramo anterior retorna sem registrar rejeição, essas duas recusas de admissão não incrementam os campos de handshake expostos ali. ([contadores HandshakeStats](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/stats.rs#L160-L289), [campos do snapshot](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/stats.rs#L549-L572))

3. `show_metrics` inclui a família `handshake` copiada do snapshot de `NodeStats`. O teste-fonte da forma da resposta verifica contadores representativos como `handshake.bad_state`, mas a família não apresenta contador direto para recusa por limite de taxa ou de pendências. `show_metrics` é documentado como consulta de contadores, não como uma visão das vagas/tokens atuais. ([renderização de `show_metrics`](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/control/queries.rs#L2520-L2550), [teste-fonte da família](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/control/queries.rs#L3184-L3275))

4. P270 confirmou que heartbeats MMP podem continuar renovando `last_recv` sem tráfego de aplicação, enquanto P271/P272 localizaram recusas de `msg1` antes da máquina de rekey. Assim, no cenário condicional desses relatórios, a liveness pode continuar visível sem um incremento de `show_metrics.handshake` que identifique o limiter como motivo. Isso não exclui sinais indiretos ou contadores do peer remoto; eles não foram rastreados nesta análise. ([heartbeat e limites da inferência](A00-P270-FIPS-PERIODIC-HEARTBEAT-REKEY-LIVENESS-2026-12-14.md), [admissão por taxa e concorrência](A00-P271-FIPS-ESTABLISHED-MSG1-RATE-LIMIT-LIVENESS-2026-12-14.md), [limite pendente compartilhado](A00-P272-FIPS-SHARED-PENDING-HANDSHAKE-LIMIT-2026-12-14.md))

## Conclusão e limites

Para a recusa local de `msg1`, a fonte oferece distinção por motivo apenas em log DEBUG (`rate_limit` versus `pending_limit`). O ramo não incrementa `HandshakeStats`, e `show_metrics` não expõe contador dedicado nem ocupação/tokens atuais para esse limiter. Se DEBUG não estiver coletado, o operador pode não ver diretamente essa causa no nó que recusou; heartbeats ainda podem manter o peer ativo. Este é um gap de observabilidade estático, não prova de que todo monitoramento ou todas as causas de rekey falho fiquem invisíveis.

O teste-fonte de `show_metrics` cobre a forma e alguns contadores, mas não submete um `msg1` recusado para afirmar o comportamento combinado. Não verifiquei filtros/retention do deployment, nem medi o efeito operacional. Nenhum código, dependência, nota, seleção, arquitetura, ADR ou snapshot mudou; Gate A00 segue PENDENTE. Um próximo requisito de revisão do candidato é contabilizar separadamente as recusas de taxa e de concorrência em métricas limitadas e testar a interação com rekey/heartbeat, sem expor endereços por amostra ou por log de alta taxa.
