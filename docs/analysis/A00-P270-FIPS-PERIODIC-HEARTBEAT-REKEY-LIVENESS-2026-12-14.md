# A00 P270 — heartbeats periódicos durante retries FMP

Data: 14/12/2026.

## Objetivo e escopo

Qualificar P269: verificar se “tráfego autenticado contínuo” exige atividade de aplicação ou se os heartbeats padrão bastam para manter um peer FMP vivo durante retries de rekey. Seguir o envio periódico, a recepção, a decisão do sweep e os testes-fonte que cobrem pares ativos e pares silenciosos. Não alterar código do candidato; nenhum teste foi executado.

## Revisão fixada

O branch `master` do FIPS foi revalidado em `10c95bf451af0ee4115f55a8a126242eec0b91aa`, o mesmo pin de P268/P269. A análise é estática do shell, dispatch e testes-fonte no SHA fixado. Nenhum build, teste, benchmark ou tráfego foi executado.

## Caminho estático

1. O tick fixo de 1 s chama `check_link_heartbeats` antes de `poll_link_rekeys`. O handler considera heartbeat devido pelo intervalo desde o último envio que retornou com sucesso; o default é 10 s. O planner reaplica primeiro a condição `time_dead && !rekey_active`; se a tentativa local está ativa, não remove e pode enviar o heartbeat devido. O envio passa por `send_encrypted_link_message`; isso não depende de tráfego de aplicação. ([ordem do tick](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/dataplane/rx_loop.rs#L827-L835), [intervalo default](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/config/node.rs#L1635-L1637) e [valor](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/config/node.rs#L1854-L1858), [planner](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/proto/mmp/core.rs#L210-L239), [envio](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/handlers/mmp.rs#L693-L712).)

2. O byte `0x51` é um heartbeat. O dispatch de entrada é no-op porque `record_recv()` já atualizou a última recepção antes da dispatch; não há resposta imediata ao heartbeat recebido. Cada peer mantém, porém, seu próprio timer e envia os próprios heartbeats. Em um link bidirecional com ambos os processos ativos, esses frames autenticados mantêm o contador de liveness avançando mesmo sem payload de aplicação. Envio bem-sucedido local, sem recepção no sentido oposto, não basta. ([dispatch de heartbeat](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/dataplane/dispatch.rs#L70-L73), [cadência e regra de recepção](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/handlers/mmp.rs#L600-L605), [liveness por frame recebido](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/handlers/mmp.rs#L762-L829).)

3. O teste-fonte `held_past_dead` cria dois nós, avança cada relógio um segundo e entrega os frames a cada passo por 40 s — acima do timeout default de 30 s — e espera que ambos mantenham a sessão. Seu comentário atribui isso aos heartbeats de cada lado. Não envia tráfego de aplicação nesse loop. O teste foi apenas inspecionado, não executado. ([avanço de relógio e tick](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/tests/settle/explore/world.rs#L450-L457), [caso de 40 s](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/tests/settle/explore/world.rs#L1017-L1056).)

4. O teste de rekey silencioso em `heartbeat.rs` cobre o outro extremo: node 1 nunca é dirigido e não responde; depois, os sends locais falham e o timeout é forçado para zero. O peer é reapado no primeiro check após expirar o `Init`. Essa fixture testa um peer efetivamente parado, não dois peers ativos trocando heartbeats enquanto as respostas de rekey se perdem. ([fixture de rekey silencioso](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/tests/heartbeat.rs#L99-L190).)

## Conclusão e limites

Atividade de aplicação não é necessária para a condição de liveness de P269. Com o default, cada peer envia heartbeat autenticado a cada 10 s, antes do link-dead default de 30 s. Se os dois peers e a via bidirecional continuam funcionando, os heartbeats recebidos podem manter a liveness durante o backoff e enquanto novos retries FMP são iniciados. Isso torna o caso uma possibilidade do modo normal idle, não apenas de um workload de aplicação contínuo.

O heartbeat não confirma que o peer recebeu o nosso: a recepção não gera resposta imediata; é a emissão independente do outro peer que cria tráfego de volta. Uma falha apenas no caminho/resposta de rekey, com heartbeats passando nos dois sentidos, pode portanto manter o link ativo enquanto o epoch atual persiste. A fonte e os testes consultados não demonstram uma falha seletiva real de rekey nem combinam heartbeat recíproco com tentativas repetidas até counters elevados. O alcance de `2^32`, a taxa real e a interação entre deployments continuam sem medição. Sem mudança de nota, seleção, dependência, arquitetura, ADR ou snapshot; Gate A00 permanece PENDENTE.
