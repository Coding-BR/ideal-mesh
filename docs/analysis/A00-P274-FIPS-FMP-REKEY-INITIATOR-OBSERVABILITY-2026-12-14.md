# A00 P274 — observabilidade do iniciador de rekey FMP no FIPS

Data: 14/12/2026.

## Objetivo, escopo e critérios

Dar sequência a P273 pelo lado iniciador: verificar o que é registrado quando um rekey de link FMP não recebe `msg2`, esgota os resends e abandona a tentativa. Distinguir esse evento do contador com nome parecido para rekey de sessão FSP. Critérios: seguir o `LinkOutput::Abandoned` até log/contadores, confirmar o que `show_metrics` expõe e conferir o que o teste-fonte da expiração afirma. Risco avaliado: o peer que rekeyou pode manter sua sessão/link e heartbeats, mas não ter contador direto de falha da tentativa.

## Revisão fixada

FIPS `master`, SHA `10c95bf451af0ee4115f55a8a126242eec0b91aa`, revalidado nesta rodada. Revisão estática; testes-fonte consultados, mas nenhum teste, build, benchmark ou tráfego foi executado.

## Evidência

1. No caminho de link, `LinkOutput::Abandoned(cause)` chama somente `log_link_abandon`. Para `Abandon::Unanswered`, essa função emite em DEBUG “FMP rekey aborted: msg1 unconfirmed after max retransmissions, abandoning cycle”. Esse é o sinal direto no iniciador; a mensagem identifica a tentativa FMP sem atribuir a causa externa (falta de resposta, descarte por rate/pending limit ou perda de caminho). O ramo não incrementa `HandshakeStats` nem chama um contador do `MetricsRegistry`. ([dispatch do abandono do link](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/handlers/rekey.rs#L433-L445), [log de abandono FMP](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/handlers/rekey.rs#L680-L702))

2. `show_metrics` publica `HandshakeStatsSnapshot`, cujos campos não contêm um contador de timeout/abandono de rekey FMP. O evento anterior também não altera seus campos. Portanto, a expiração do rekey de link não aparece como contagem direta nessa família; P273 identificou a mesma ausência para as recusas locais de admissão. ([campos do snapshot de handshake](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/stats.rs#L549-L572), [família servida por `show_metrics`](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/control/queries.rs#L2520-L2550))

3. Existe `session.rekey_unanswered`, mas ele pertence à camada FSP: o caminho `run_session_step` incrementa o contador quando um rekey de sessão iniciado pelo nó não recebe um `SessionAck` legível no timeout, e emite log INFO dizendo que a sessão foi mantida. A referência de métricas também descreve `SessionAck`. Não é um proxy para abandono de rekey **de link FMP**, cujo caminho anterior não toca esse contador. ([caminho FSP e incremento](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/handlers/rekey.rs#L951-L969), [definição da métrica FSP](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/docs/reference/metrics.md#L379))

4. O teste-fonte `rekey_attempt_ceiling` cobre o lado temporal: cria um par, não entrega resposta ao rekey, observa os `msg1` reenviados e confirma que a tentativa termina até o limite de 31 s. A fixture retorna o instante de término e cópias enviadas; não afirma um contador `show_metrics` para o abandono FMP. Foi inspecionada, não executada. ([fixture e asserções do teto](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/tests/rekey_attempt_ceiling.rs#L31-L90))

5. Com P270–P273, o cenário de observabilidade fica delimitado: o receptor pode registrar `rate_limit`/`pending_limit` em DEBUG; o iniciador registra em DEBUG que `msg1` ficou sem confirmação depois das retransmissões; nem os dois eventos têm contador dedicado no `show_metrics` de handshake. Heartbeats separados ainda podem manter o link vivo. Se DEBUG não é coletado nos dois lados, esse caminho não fornece um sinal direto para correlacionar causa e consequência no snapshot. Sinais indiretos não foram examinados em todos os subsistemas.

## Conclusão e limites

O iniciador tem um log DEBUG genérico ao abandonar um ciclo de rekey FMP por falta de confirmação, mas não um contador exportado dedicado. `session.rekey_unanswered` não resolve a lacuna porque conta rekeys FSP. Com a recusa de admissão do receptor também limitada a DEBUG, `show_metrics` pode não explicar por que uma tentativa de link rekey não avançou mesmo com liveness ativa.

O código não prova que o cenário seja comum, persistente ou explorável. Os logs são sinais disponíveis se o filtro os coletar; filtros e correlação de logs do deployment não foram verificados. A fixture consultada confirma prazo/retries em fonte, não observabilidade runtime. Sem alteração de código, dependência, arquitetura, ADR ou snapshot; Gate A00 permanece PENDENTE. Para o candidato Ideal Mesh, manter a exigência proposta em P273: contadores de baixa cardinalidade separados para recusa de admissão FMP por causa e para abandono de rekey de link FMP, sem usar as métricas FSP como substituto.
