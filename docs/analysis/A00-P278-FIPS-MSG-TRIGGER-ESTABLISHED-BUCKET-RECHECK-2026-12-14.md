# A00 P278 — gatilho por mensagens e bucket de rekey FIPS

Data: 14/12/2026.

## Objetivo e critérios

Verificar se o dimensionamento default do bucket inbound EstablishedLink inclui os dois gatilhos de rekey FMP: tempo e número de mensagens. Critério: confrontar os parâmetros usados na derivação com o predicado real de início e calcular um cenário sincronizado, limitado e reproduzível por aritmética. Risco: confundir uma recusa condicional do limiter com defeito ou indisponibilidade observada.

## Revisão fixada e método

FIPS `master`, SHA `10c95bf451af0ee4115f55a8a126242eec0b91aa`; `git ls-remote` confirmou novamente que o ponteiro remoto coincide com o pin. Leitura estática de `rate_limit.rs`, o construtor dos dois limiters em `node/mod.rs`, a construção de parâmetros em `handlers/rekey.rs`, o predicado do core em `machine.rs`, defaults em `params.rs` e documentação de configuração. Código externo não foi executado.

## Evidências

1. **A derivação não recebe o gatilho por mensagens nem uma taxa de tráfego.** O construtor chama `derive_established_bucket` com `max_peers`, `node.rekey.after_secs`, `handshake_max_resends` e o bucket de estranhos como fallback. A fórmula calcula burst `max_peers` e taxa `(max_peers / max(after_secs, 1)) × (1 + max_resends)`, com piso de 1/s. `after_messages` e uma taxa de quadros por link não são parâmetros dessa derivação. ([chamada do construtor](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/mod.rs#L893-L918), [fórmula](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/node/rate_limit.rs#L284-L316))

2. **O gatilho FMP é por tempo OU por contador.** Os defaults de link são 120 s e 65.536 mensagens. `link_params` leva `node.rekey.after_messages` ao parâmetro `messages`; no core, a condição que começa um rekey inclui `timed || counter >= cfg.messages`. A condição de contador não depende de `trigger_at`, que é a parte afetada pelo jitter temporal. ([parâmetros de link](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/handlers/rekey.rs#L144-L158), [defaults](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/proto/rekey/params.rs#L112-L142), [predicado do core](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/proto/rekey/machine.rs#L2731-L2761), [referência de configuração](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/docs/reference/configuration.md#L455-L467))

3. **Cenário calculado para uma onda de mensagem, não uma medição.** Suponha 128 peers no default, cada link enviando 1.000 quadros por segundo, com contadores alinhados. O limiar de 65.536 chega em 65,536 s, antes mesmo do trigger temporal mais cedo de 105 s; o trigger de mensagem não espalha esses inícios pelo jitter. Se todos os peers iniciarem ao mesmo tempo, não receberem resposta e entregarem cada cópia ao mesmo nó, cada tentativa default pode enviar msg1 inicial e resends nos segundos 1, 3, 7 e 15. O rung configurado de 31 s fica depois do prazo de rekey de 30 s. Isso resulta em até 640 cópias na janela de 15 s. Com o bucket cheio no início, burst 128 mais refill de `6,4 × 15 = 96` dá no máximo 224 admissões nessa janela; nesse modelo, pelo menos 416 cópias são recusadas. ([ladder e prazo](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/handlers/rekey.rs#L83-L103), [agenda de msg1](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/proto/rekey/params.rs#L22-L35), [defaults do bucket](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/docs/reference/configuration.md#L271-L296))

4. **O resultado depende de perda e sincronização.** O limite de 640 requer que todas as tentativas consumam os resends e que todas as cópias cheguem ao bucket no mesmo nó; respostas bem-sucedidas encerram o ciclo e reduzem o volume. O bucket pode recusar `msg1` antes do core, e o iniciador não recebe uma resposta específica de `RateLimit`; para ele, a tentativa fica sem resposta e segue a escada normal. O cálculo não demonstra falha em deployment, rekey permanentemente bloqueado ou exploração. ([recusa antes do core](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/handlers/handshake.rs#L491-L521), [expiração e backoff](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/proto/rekey/machine.rs#L2674-L2697))

## Conclusão e próximo critério de avaliação

O bucket default foi dimensionado em função do intervalo temporal e do orçamento configurado de retransmissões. O gatilho por mensagens pode vencer antes desse intervalo e sem jitter temporal; portanto, a fórmula não dá um limite de admissão para uma onda causada por volume de tráfego. No cenário condicional acima, a oferta chega a 640 msg1 em 15 s, para até 224 tokens disponíveis. Isso amplia P276: é um limite analítico sob tráfego e perda sincronizados, não uma observação de falha.

Para a avaliação do Ideal Mesh, um perfil de capacidade deve declarar um envelope de quadros por peer ou tratar a recusa temporária de rekeys por volume como comportamento deliberado, com recuperação/liveness avaliadas. Um cenário integrado futuro deve variar separadamente taxa de quadros, alinhamento dos contadores e taxa de respostas perdidas, e verificar tanto a recusa dentro da onda quanto o progresso depois do backoff. Esta análise não altera nota ou seleção de candidato.

## Escopo e limites

Sem alterações de código, dependências, interfaces do Ideal Mesh, arquitetura, ADR, snapshot ou configuração upstream. Nenhum teste, build, benchmark ou tráfego foi executado. A projeção usa defaults documentados e fonte fixada; não representa deployment nem carga medida. Gate A00 permanece PENDENTE.
