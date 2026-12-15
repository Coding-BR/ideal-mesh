# A00 P396 — compatibilidade do relógio fake e observação do limiter FMP

Data: 15/12/2026. Revisão estática do HandshakeRateLimiter FMP no source FIPS v0.5.3 fixado em `f4a5b4a8e61e340e6be7551608109a5c399f8353`, como preparação da fixture P393. Nenhum teste, build ou tráfego foi executado.

## Evidência do caminho atual

`TokenBucket` já oferece `with_params_at` e `try_acquire_at`, mas `HandshakeRateLimiter::start_handshake` chama `try_acquire`, que lê `Instant::now()`. O handler `handle_msg1` primeiro calcula a classe e chama `start_handshake`; ao recusar, registra `refused_by` apenas no log DEBUG e retorna. A ordem interna é `PendingLimit` antes de `RateLimit`; a admissão consome um token e então incrementa o slot RAII.

Os helpers de teste também têm comportamento temporal: `TokenBucket::available`, `tokens`, `reset` e `time_until_available` chamam `Instant::now()` e atualizam `last_refill`; `HandshakeRateLimiter::can_start_handshake` e `reset` os usam. Depois de instalar relógio fake, chamar esses helpers misturaria a leitura real com o relógio controlado e alteraria o estado que a fixture está medindo. `capacity` e `pending_count` não atualizam o relógio.

Referências no pin: [TokenBucket com instante explícito e helpers temporais](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/rate_limit.rs#L89-L203), [ordem e resultado de `start_handshake`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/rate_limit.rs#L373-L427), [classificação e observabilidade atual de `handle_msg1`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/handshake.rs#L584-L615), [desenho inicial da seam](A00-P383-FIPS-V053-FMP-LIMITER-CLOCK-SEAM-DESIGN-2026-12-14.md), [traço da fixture multi-peer](A00-P393-FIPS-V053-MULTIPEER-FMP-LIMITER-FIXTURE-TRACE-2026-12-14.md).

## Desenho mínimo para a fixture integrada

1. Em `#[cfg(test)]`, permitir definir uma origem `Instant` monotônica no próprio `HandshakeRateLimiter`. Ao ativar a seam após o Node e seus buckets existirem, reancorar `last_refill` nos dois buckets sem alterar a quantidade de tokens; avançar depois apenas o instante fake. O caminho normal continua usando `Instant::now()` e `try_acquire`.
2. Manter o handler chamando o mesmo `start_handshake(class)`. Quando a seam estiver ativa, esse método deve encaminhar a leitura fake a `try_acquire_at`; assim, a fixture mede a instância compartilhada real do hub em vez de um bucket simulado. Não reancorar a cada avanço, pois isso apagaria o tempo de refill acumulado.
3. Em compilação de teste, contar no wrapper o par `(classe, resultado)` — admitido, `RateLimit` ou `PendingLimit` — no ponto de decisão de `start_handshake`. Snapshot/deltas depois do setup evitam zerar buckets ou slots. Correlacionar cada delta com a entrega manual do `ReceivedPacket` mantida pela fixture. A contagem é de decisão do limiter, anterior à autenticação Noise; usar msg1s genuínas para não confundir admissão com handshake autenticado.
4. Enquanto o relógio fake estiver ativo, não consultar `available`, `tokens`, `time_until_available`, `can_start_handshake` ou `reset` atuais. Ou esses helpers também recebem explicitamente o mesmo instante, ou a fixture valida refill pelos resultados observados do próprio handler. `pending_count` é seguro para conferir soltura do slot; o teste de P393 mantém `max_pending` acima do burst e espera delta `PendingLimit = 0`.
5. Conservar separado o `now_ms` da agenda de retry: relógio fake do bucket decide refill; `resend_pending_rekeys(now_ms)` decide vencimento do retry. A sequência continua exigindo burst de classe EstablishedLink, msg1 perdido antes do handler, msg2 perdido depois da admissão, refill, retry e cutover por peer.

## Critério e limites

O observador deve mostrar para três msg1 de rekey entregues no mesmo instante e bucket EstablishedLink com burst 1: `admitted=1`, `RateLimit=2`, `PendingLimit=0`. Um pacote descartado antes do handler não muda esses deltas; uma recusa observada após chamar o handler muda. Depois do refill, os peers recusados devem concluir retry/cutover. Os contadores são somente de teste, não telemetria nem API de produção.

Isto detalha a seam e evita falsos resultados provocados pelos helpers temporais existentes; não implementa nem executa o caso. Sem mudança no FIPS, em dependências, arquitetura, notas ou seleção. P292-FIP-02, Gate A00 e P35 continuam pendentes.
