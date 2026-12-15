# A00 P399 — sequência de retry espaçada no limiter FMP (FIPS v0.5.3)

Data: 15/12/2026. Refinamento estático do traço P393 no source FIPS v0.5.3 pinado em `f4a5b4a8e61e340e6be7551608109a5c399f8353`. Nenhum patch no FIPS, teste, build ou tráfego foi executado.

## Parâmetros e relógios

Manter a topologia de quatro Nodes e uma única fixture por execução: hub 0, spokes 1–3. Depois de estabelecer os links, configurar o bucket `EstablishedLink` do hub com burst 1 e refill 1 token/s. O setup usa a classe `Stranger`; antes de processar os três rekeys, reancorar o relógio test-only do mesmo limiter preservando seu token disponível. O seam e o observador ainda precisam ser implementados conforme P396. Antes de T0, envelhecer ambos os registros ActivePeer de cada enlace e manter o hub somente como responder, conforme P401 e a consolidação P402.

Capturar `retry_base_ms = Node::now_ms()` depois dos três envios iniciais. Esse timestamp só dirige `resend_pending_rekeys`; o refill avança o `Instant` fake separado. Para não depender de qual peer venceu por identidade/ordem de alocação, chamar de A o primeiro msg1 entregue ao hub em T0 e identificar B/C pelas origens dos pacotes retidos.

A configuração padrão de retry é intervalo 1.000 ms, backoff 2 e orçamento de cinco reenvios ([defaults](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/node.rs#L136-L145)). `initiate_rekey` agenda o primeiro retry no intervalo inicial. Cada envio bem-sucedido atualiza a próxima deadline a partir do `now_ms` da chamada: o primeiro resend agenda +2 s, o segundo +4 s. `poll_rekey_resends` emite no máximo um resend por candidato em cada chamada; uma chamada atrasada não reproduz em rajada todos os deadlines perdidos. Para o traço abaixo, cada Node tem somente um peer em rekey, e o pacote descartado de A é retirado depois do envio ter sucesso e antes de chegar ao handler do hub. [Configuração](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/node.rs#L89-L111) · [agenda/reagendamento](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/rekey.rs#L496-L595) · [decisão pura de resend](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/proto/fmp/core.rs#L787-L813) · [fórmula da próxima deadline](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/proto/fmp/core.rs#L965-L968) · [bucket com instante explícito](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/rate_limit.rs#L89-L130).

## Linha do tempo proposta

| Tempo do bucket | Ação e entrega | Resultado esperado no hub |
|---|---|---|
| T0 | Entregar os três msg1 iniciais em ordem fixa. O primeiro, A, consome o token; reter a resposta real do hub para A e descartar esse msg2. | Delta acumulado: 1 admitido, 2 `RateLimit`, 0 `PendingLimit`. |
| T1 = retry_base + 1 s | A envia seu primeiro retry; retirar o pacote da fila sem chamar `handle_msg1`. O envio loopback foi bem-sucedido, então o contador de resend de A avança. | Nenhuma alteração nos contadores do limiter do hub. A próxima deadline de A passa a T3. |
| T2 = retry_base + 2 s | Chamar apenas o spoke B em `resend_pending_rekeys`, entregar seu primeiro retry e a resposta msg2, depois conduzir cutover/frame autenticado. | Um token reposto: B é admitido e progride. |
| T3 = retry_base + 3 s | Chamar A quando seu segundo retry vence. Entregar o mesmo msg1 ao hub, receber e entregar o msg2 reenviado; comparar os bytes com o msg2 retido em T0, confirmar que o índice pending de A não mudou e completar cutover/frame. | Um token reposto: A é admitido como repetição da pending existente, sem `bad_state`. |
| T4 = retry_base + 4 s | Chamar apenas o spoke C e entregar seu primeiro retry e msg2; completar cutover/frame. | Um token reposto: C é admitido e progride. |

Após T4, os deltas agregados devem ser `admitted=4`, `RateLimit=2`, `PendingLimit=0`: três mensagens iniciais (uma aceita, duas recusadas), uma perda antes do handler (sem delta), um retry de B, o retry repetido de A que recupera a resposta, e um retry de C. A responder existente conserva sua pending entre T0 e T3; as recusas iniciais de B/C não criam pending. O limite de pending deve ficar acima do pequeno número de handlers simultaneamente processados.

A ordem em T0 identifica A dinamicamente; não assumir que é o spoke de menor índice. As chamadas de resend devem ser dirigidas a um spoke por vez, sem chamar o tick de todos os nós num horário atrasado: isso evita disparar juntos retries que estavam vencidos desde T1. A cada retry, registrar o peer, ordinal, classe, resultado do limiter e estado da sessão via observador somente de teste. O observador atual não é telemetria de produção.

## Critérios de conclusão e limites

A fixture integrada ainda precisa provar, para A, B e C, envio de dados autenticados e heartbeat nos dois sentidos após cutover, com pending resolvida; para A, também a resposta exata em bytes. Preservar a mesma topologia loopback por toda a sequência (P397). Validar que os msg1 chegam classificados como `EstablishedLink` (P394/P395) e que o retry de A atravessa o bucket novamente após refill (P396).

Esse traço torna explícito como intercalar duas recusas iniciais, perda pré-handler e recuperação de msg2 sem criar retry em rajada. É uma agenda de execução proposta, não resultado obtido; a seam, as métricas test-only e a fixture multi-peer ainda não existem/executaram. P292-FIP-02, Gate A00 e P35 permanecem pendentes; nenhuma nota, seleção, dependência ou arquitetura muda. [P393 — fixture hub-spoke](A00-P393-FIPS-V053-MULTIPEER-FMP-LIMITER-FIXTURE-TRACE-2026-12-14.md) · [P396 — relógio e observador](A00-P396-FIPS-V053-TEST-CLOCK-OBSERVER-COMPATIBILITY-2026-12-15.md) · [P398 — controle de recuperação em par](A00-P398-FIPS-V053-LOST-REKEY-MSG2-RECOVERY-COVERAGE-2026-12-15.md).
