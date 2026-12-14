# A00 P277 — cobertura de testes do limiter durante retries de rekey FIPS

Data: 14/12/2026.

## Objetivo e critérios

Verificar se a cobertura-fonte do pin FIPS atual combina a escada de retries de rekey de link, o bucket compartilhado para msg1 de links estabelecidos e a consequência de recusas por taxa no fluxo de múltiplos peers. O critério é distinguir testes unitários dos componentes de um cenário integrado que exercite admissão/recusa e recuperação após retry. Risco da revisão: tomar a presença de testes separados como prova da interação completa, ou declarar ausência em toda a suíte a partir de uma busca dirigida.

## Revisão fixada e método

FIPS, refs/heads/master, SHA 10c95bf451af0ee4115f55a8a126242eec0b91aa. O ponteiro remoto foi conferido em 14/12/2026 e coincide com o pin. Leitura estática dirigida de rate_limit.rs, rekey_attempt_ceiling.rs, discovery_msg1_cap.rs, handshake_lines.rs e do índice node/tests/mod.rs. Código externo não foi executado.

## Evidências

1. **O núcleo do bucket é testado separadamente.** rate_limit.rs verifica capacidade/refill, admissão de tokens, recusa por exaustão, separação Stranger/EstablishedLink e a derivação default de burst 128 e taxa 6,4/s. A exaustão explícita de cinco tokens usa a classe Stranger; a fixture de classes consome três tokens EstablishedLink e confirma RateLimit no próximo. São verificações determinísticas do limiter, sem peers, timers de rekey ou entrega de mensagens pelo handler. ([testes de exaustão](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/node/tests/rate_limit.rs#L153-L171), [separação de buckets e derivação default](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/node/tests/rate_limit.rs#L237-L284))

2. **A escada de rekey de link é coberta sem exercitar o limiter de entrada.** rekey_attempt_ceiling.rs cria um par de nós, inicia uma tentativa em um só link, não dirige o peer silencioso e conta os msg1 enviados pelo iniciador até o teto de 31 segundos. Isso verifica retries e término de uma tentativa sem resposta, mas não faz os msg1 chegarem a handle_msg1 do peer nem testa a recusa pelo bucket EstablishedLink compartilhado. ([fixture e contagem de cópias](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/tests/rekey_attempt_ceiling.rs#L23-L58), [assertions de prazo](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/tests/rekey_attempt_ceiling.rs#L60-L86))

3. **Há chamadas reais ao handler em outros testes, mas em escala menor e com outro objetivo.** handshake_lines.rs passa oito msg1 de um peer estabelecido pelo handle_msg1 e verifica supressão de logs e decisão do peer. Não esgota deliberadamente o bucket nem afirma o resultado de uma recusa RateLimit ou uma retomada por retry/backoff. ([entrega pelo handler](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/tests/handshake_lines.rs#L50-L64), [caso de oito msg1](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/tests/handshake_lines.rs#L159-L173))

4. **O limite de descoberta é outro caminho.** discovery_msg1_cap.rs verifica a quantidade de msg1 enviados por uma tentativa disparada por um anúncio mDNS a um socket silencioso. A fixture mede o teto de envio de uma descoberta; não cobre peers estabelecidos recebendo retries pelo bucket do nó. ([fixture de descoberta](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/tests/discovery_msg1_cap.rs#L39-L63), [casos de teto](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/tests/discovery_msg1_cap.rs#L65-L93))

## Conclusão

Nas fixtures específicas revisadas, os componentes do cenário P276 são cobertos em separado, mas não encontrei um caso integrado que alinhe vários peers estabelecidos, entregue seus retries ao mesmo bucket inbound, provoque recusas RateLimit e acompanhe o próximo retry/backoff até eventual progresso. Isso sustenta uma lacuna de cobertura para essa interação, não demonstra defeito, falha persistente ou exploração. A busca foi dirigida às fontes e fixtures listadas; não afirmo inexistência de qualquer teste equivalente em módulos não inspecionados.

Uma avaliação integrada futura pode usar relógio determinístico e peers estabelecidos controlados, registrar quantos msg1 são admitidos/recusados durante a onda e continuar a simulação após o backoff para observar progresso. Também deve separar recusas transitórias de uma conclusão de perda permanente do peer. Este relatório não altera o candidato, notas ou critérios do Gate A00.

## Escopo e limites

Não houve mudança em código upstream ou próprio, dependências, arquitetura, ADR, snapshot ou seleção. Nenhum teste, build, benchmark ou tráfego foi executado; esta foi uma revisão estática das fontes citadas. Gate A00 permanece PENDENTE.
