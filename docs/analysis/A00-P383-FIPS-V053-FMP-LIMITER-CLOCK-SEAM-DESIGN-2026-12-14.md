# A00 P383 — viabilidade de relógio de teste no limiter FMP v0.5.3

Data: 14/12/2026. Análise estática complementar a P382; nenhum teste, build ou candidato foi executado.

## Objetivo e aceite

Determinar o menor ajuste de teste necessário para exercitar refill e recusa no mesmo HandshakeRateLimiter usado pelo handler FMP, com vários peers. Aceite: separar relógio dos retries do relógio do bucket, conferir se o TokenBucket já permite receber um horário e propor uma seam de teste que não mude o caminho de produção.

## Revisão fixada e método

FIPS v0.5.3, commit f4a5b4a8e61e340e6be7551608109a5c399f8353. Leitura estática de rate_limit.rs, node/mod.rs, handlers/handshake.rs, handlers/rekey.rs e helpers de teste em node/tests/session.rs. P383 transforma a lacuna P292-FIP-02/P382 num desenho técnico; não altera o candidato upstream.

## Evidências

1. **O bucket já aceita um horário fornecido, mas o wrapper FMP não o encaminha.** TokenBucket expõe with_params_at e try_acquire_at, que exigem leituras do mesmo relógio. HandshakeRateLimiter::start_handshake, porém, chama try_acquire, que usa Instant::now; o limiter não tem campo clock nem método set_clock. [API do TokenBucket](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/rate_limit.rs#L89-L138) · [HandshakeRateLimiter](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/rate_limit.rs#L335-L430).

2. **O Node cria os buckets FMP antes do teste poder pausar o relógio.** msg1_rate_limiter é um campo do Node e build_msg1_rate_limiter cria os dois TokenBucket na construção do Node. Isso difere de SessionSetupRateLimiter: sua função clock é configurável em testes e os buckets por link usam a leitura atual no caminho try_admit. Uma seam instalada depois da criação do Node precisa reancorar last_refill dos dois buckets ao relógio de teste, preservando a quantidade de tokens existente; caso contrário mistura Instant de origens diferentes. [Campo e construção do Node](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/mod.rs#L731-L735) · [construtor do limiter FMP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/mod.rs#L850-L864) · [seam já usada por SessionSetup](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/rate_limit.rs#L474-L530).

3. **O relógio da escada FMP já é controlável separadamente.** resend_pending_rekeys recebe now_ms como argumento, e a fixture walk_ladder_losing_msg2s chama a escada em tempos determinados. Isso controla quando um retry vence, mas não o refill do bucket, que ainda lê std::time::Instant. Portanto, o teste P292 precisa coordenar dois domínios: now_ms para retry e a seam do TokenBucket para admitir/recusar. [Agenda de retries](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/rekey.rs#L491-L530) · [fixture de escada](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/session.rs#L1564-L1594).

4. **Desenho mínimo para uma futura fixture.** Sob cfg(test), acrescentar a HandshakeRateLimiter uma função clock e set_clock. O setter deve fixar last_refill de ambas as classes na leitura inicial do relógio de teste sem alterar tokens existentes. start_handshake deve chamar try_acquire_at com a leitura injetada no build de teste; no build normal, manter try_acquire como hoje. Para satisfazer os contadores de P292, acrescentar observação de teste para os resultados admitido, RateLimit e PendingLimit no caminho de handle_msg1; o handler atual retorna sem contador agregado quando recusa e registra somente DEBUG. Usar uma topologia hub com vários peers já estabelecidos, deixar o bucket EstablishedLink abaixo do número de msg1 em rajada e manter max_pending alto para que PendingLimit não mascare RateLimit. Com entrega manual, perder alguns msg1 antes do hub e alguns msg2 depois da admissão em casos separados; depois avançar o relógio fake do bucket e conduzir a agenda com now_ms separado; observar retry, cutover, tráfego autenticado nos dois sentidos e heartbeat. Isso distingue recusa do limiter de perda no transporte e não usa heartbeat sozinho como prova de progresso. [Recusa atual no handler](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/handshake.rs#L590-L615) · [requisito P292-FIP-02](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md#L135).

## Conclusão e limites

O núcleo TokenBucket já oferece operação com horário explícito, então o teste integrado não exige substituir o algoritmo nem mudar o comportamento do protocolo. A lacuna fica no wrapper HandshakeRateLimiter e na observação de resultados do handler. Uma seam cfg(test), com reancoragem explícita dos buckets inicializados no Node, é um desenho plausível; nenhum patch foi criado ou compilado. O desenho não decide limite de produto, ritmo de retry ou política de liveness.

Sem alteração de código, dependências, SPEC, ADR, snapshot, notas ou seleção. Gate A00 e aceite P35 continuam pendentes. P292-FIP-02 permanece critério futuro, não resultado validado.
