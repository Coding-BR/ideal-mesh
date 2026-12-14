# A00 P272 — limite compartilhado de handshakes FIPS pendentes

Data: 14/12/2026.

## Objetivo, escopo e critérios

Complementar P271: verificar se a separação dos buckets de taxa também isola `msg1` estabelecido do teto de handshakes pendentes. A interface sob revisão é o caminho de admissão inbound de `msg1`; heartbeat/liveness é usado apenas para qualificar o efeito já documentado em P270. Critérios: seguir a ordem dos limites, mapear quem consome uma vaga e quando ela é liberada, conferir o default e os testes-fonte. Risco sob exame: handshakes estranhos admitidos podem ocupar o teto comum e atrasar um `msg1` de rekey. A possibilidade no código não demonstra que o teto possa ser alcançado em deployment.

## Revisão fixada

FIPS `master`, SHA `10c95bf451af0ee4115f55a8a126242eec0b91aa`, revalidado nesta rodada. Revisão estática de código, configuração e testes-fonte. Nenhum teste, build, benchmark, script upstream ou tráfego foi executado.

## Evidência

1. `HandshakeRateLimiter::start_handshake` verifica `pending >= max_pending` antes de selecionar/tentar adquirir o bucket de classe. O contador e o teto são campos únicos no limiter; o ramo `PendingLimit` vale para `Stranger` e `EstablishedLink`. Uma recusa por teto cheio ocorre antes de consumir token da taxa. Separar os buckets evita que tokens de estranhos esgotem diretamente o bucket de rekey; não separa o teto de concorrência. ([limiter, ordem e estado compartilhado](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/node/rate_limit.rs#L339-L425))

2. O construtor passa `node.limits.max_pending_inbound` ao mesmo limiter que recebe as duas classes. O default documentado é 1.000 handshakes pendentes. Qualquer `msg1` que passe seu bucket de taxa — inclusive de um estranho — toma uma vaga; quando o contador está cheio, um rekey estabelecido também recebe recusa. ([construção do limiter](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/mod.rs#L966-L985), [default e descrição da configuração](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/docs/reference/configuration.md#L13-L15), [campo de configuração](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/config/node.rs#L26-L31))

3. `handle_msg1` mantém o guard `_slot` até `msg1_body` retornar; assim a vaga persiste durante o processamento do handler, incluindo os pontos assíncronos que ele atravessa. Ao retornar, `Drop` libera a vaga. O código loga o motivo específico em `refused_by` e volta sem enviar resposta para o `msg1` recusado. ([lifetime do guard no handler](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/handlers/handshake.rs#L503-L535), [teste-fonte do guard durante o handler](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/tests/unit.rs#L3778-L3844), [liberação por `Drop`](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/node/tests/rate_limit.rs#L203-L225))

4. Há teste-fonte de teto que recusa a quarta admissão quando `max_pending=3`, além de teste de liberação do guard. Esses testes exercitam o limb de concorrência; o trecho de testes consultado não combina ocupação por estranhos, recusa de `EstablishedLink` e heartbeats ativos. Nenhum teste foi executado. ([teste do teto](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/node/tests/rate_limit.rs#L138-L159), [teste de liberação](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/node/tests/rate_limit.rs#L203-L225))

5. Heartbeats MMP continuam fora do limiter de `msg1`, como documentado em P270. Logo, se o teto compartilhado recusar um `msg1` estabelecido enquanto frames heartbeat ainda passam nos dois sentidos, liveness pode seguir avançando sem esse `msg1` atingir o core de rekey. Essa combinação continua inferência estática; não houve reprodução nem medição do tempo que um handler ocupa uma vaga.

## Conclusão e limites

P271 precisava de uma qualificação: o bucket de taxa para estranhos é independente, mas a capacidade de handshakes pendentes não é. Um conjunto de handshakes estranhos admitidos pode, condicionalmente, ocupar as vagas comuns e fazer o limiter recusar temporariamente um rekey estabelecido; quando o teto enche, o `msg1` recusado não consome token da taxa, e a vaga volta quando um handler termina. Heartbeats podem manter a liveness durante esse intervalo sem completar o rekey.

O default de 1.000, a taxa de admissão e o guard por handler limitam o quadro descrito; a fonte consultada não prova que o teto seja alcançável sob carga típica, nem demonstra recusa sustentada, impacto de serviço ou travamento do rekey. Atualiza a leitura de P271, sem mudar código, seleção, arquitetura, ADR ou snapshot. Gate A00 permanece PENDENTE.
