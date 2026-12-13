# A00 P201 — rechecagem da fila NAT no FIPS `master`

Data: 13/12/2026.

## Objetivo e escopo

Revalidar no FIPS `master` atual o backlog NAT registrado em P128, que estava fixado no release v0.5.3. Snapshot consultado: `f89d36765d0e2acf028aea2e5a82481036c13052`, ainda igual ao head remoto de `master` nesta data. Leitura estática do canal, dos produtores e do batching; sem build, testes, Netlink ou medição.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Fila de comandos | `NatDriver::start` cria `commands` com `crossbeam_channel::unbounded`. `submit` e `submit_acked` apenas enviam; não retornam erro de capacidade nem esperam espaço. | A fila downstream de `NatCommand` não tem limite explícito. |
| Transferência dos eventos | O canal `PoolEvent` do gateway é bounded em 64 itens, mas o loop principal o consome e `events::apply` enfileira a mudança no NAT antes de retornar. Esse canal anterior não fornece backpressure enquanto o loop continua consumindo. | O limite de 64 não limita o histórico de comandos que já foi transferido ao worker. |
| Entrada de mappings | O resolver mantém até 64 consultas `.fips` concorrentes e cada query nova pode aguardar as regras por até 2 s. A pool limita mappings vivos a 1.000 e novas alocações a burst de 50 e depois 10/s. No teto, uma nova alocação pode substituir o mapping mais antigo que nunca carregou tráfego, emitindo remoção e criação. | Há limites à concorrência e à taxa de produção, mas eles não definem o tamanho da fila NAT ao longo do tempo. A rota de churn no teto depende de candidatos ainda não usados e respostas upstream válidas. |
| Worker e batching | O worker drena mensagens pendentes com `try_iter()` para um `Vec` e chama `table.apply(&batch)`. O `NatManager::apply` aplica os comandos desejados e faz um rebuild por lote; o batch Netlink é enviado em uma transação e a espera da confirmação tem timeout de socket configurado em 5 s. | Um atraso de confirmação reúne comandos numa única reconstrução. O atraso isolado não prova crescimento contínuo: é preciso comparar o custo completo de cada lote com a taxa de comandos que chega. |

## Resultado e classificação

**A propriedade de capacidade ilimitada registrada em P128 permanece no `master`, mas o crescimento operacional do backlog segue sem demonstração.** O caminho atual tem teto de 64 queries concorrentes e token bucket de novas alocações; em churn por evicção, a taxa pode chegar a dois comandos por nova alocação, após o burst. O worker agrupa o que acumulou em uma reconstrução, portanto a existência do canal unbounded não basta para afirmar que a fila cresce sem limite sob uma falha ou uma confirmação lenta.

O cenário de risco exige que a produção sustentada de comandos supere o processamento dos lotes por tempo suficiente. A duração real de staging/encode/rebuild, tamanho da fila, memória e efeito no tráfego não foram medidos. Classifico como risco condicional de recurso e latência, sem exploração remota demonstrada e sem alteração de nota ou adoção. P128 continua restrito ao release v0.5.3; P201 confirma o contrato da fila no snapshot `master`.

## Limites e próximo passo

- Sem alteração no FIPS upstream, build, testes, Netlink ou benchmark.
- Para quantificar impacto, medir profundidade da fila, tamanho dos lotes e tempo total de `apply` sob consultas válidas com candidatos de evicção não usados e confirmação Netlink lenta/ausente; comparar produção máxima limitada pelo resolver/pool ao throughput do worker.
- Gate A00 segue PENDENTE.

## Fontes fixadas

- [FIPS `nat.rs` — fila unbounded e `submit`](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nat.rs#L1090-L1157) · [worker drena e aplica cada lote](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nat.rs#L1192-L1256)
- [FIPS `nat.rs` — `NatManager::apply` reconstrói uma vez por lote](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nat.rs#L988-L1053) · [timeout da confirmação Netlink](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nat.rs#L62-L71) · [batch enviado em uma transação](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nat.rs#L1710-L1718)
- [FIPS `events.rs` — eventos viram comandos sem esperar o worker](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/events.rs#L16-L50) · [canal de eventos e loop principal](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/bin/fips-gateway.rs#L601-L608) · [loop que consome os eventos](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/bin/fips-gateway.rs#L719-L739)
- [FIPS `dns.rs` — 64 queries concorrentes e timeout de 2 s para regras](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/dns.rs#L23-L29) · [limite de concorrência](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/dns.rs#L332-L379) · [espera das regras](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/dns.rs#L690-L703)
- [FIPS `pool.rs` — teto e taxa de mappings](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/pool.rs#L12-L22) · [evicção e alocação no teto](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/pool.rs#L1388-L1460)
