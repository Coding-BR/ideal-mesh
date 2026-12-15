# A00 P398 — cobertura existente para msg2 de rekey perdido (FIPS v0.5.3)

Data: 15/12/2026. Rechecagem estática da etapa de perda de resposta descrita em P393, no FIPS v0.5.3 pinado em `f4a5b4a8e61e340e6be7551608109a5c399f8353`. Nenhum teste, build ou tráfego foi executado.

## Controle existente de um par

`rekey_pair_with_held_msg2` cria dois Nodes, estabelece o link, dispara um rekey, entrega o msg1 ao responder e retira o msg2 real da fila do iniciador. O teste `a_resent_rekey_msg1_draws_the_held_msg2_and_the_rekey_completes` descarta esse msg2, avança a agenda do iniciador em 1 s e chama `resend_pending_rekeys`. O msg1 repetido passa de novo por `handle_msg1`; o teste verifica que o `bad_state` não aumenta, o índice pending do responder continua igual, a resposta reenviada é byte a byte o msg2 perdido e o iniciador completa o rekey. Depois, ambos fazem cutover e tráfego de dados autenticado nos dois sentidos.

O comportamento do handler corresponde a esse resultado: enquanto existe uma sessão pending no responder, o snapshot leva `held_answer` ao classificador. Se o digest do msg1 recebido coincide com o digest que armou aquela pending, `establish_inbound` escolhe `ResendRekeyMsg2`; o handler chama `answer_msg1` com os bytes guardados. Um msg1 diferente é recusado como `PendingSession`, sem armar outra pending. [Fixture do par](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/session.rs#L1446-L1535) · [teste de retry, bytes e cutover](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/session.rs#L2031-L2115) · [snapshot da pending](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/handshake.rs#L221-L245) · [classificador do msg1 repetido](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/proto/fmp/core.rs#L884-L908) · [reenvio pelo handler](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/handshake.rs#L937-L952) · [armazenamento da resposta](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/handshake.rs#L1044-L1060).

## Limite em relação a P292-FIP-02

Essa cobertura é um controle forte para o mecanismo de recuperação: usa o Node real, o limiter real e o msg2 wire real, e confirma a resposta exata e o cutover. Porém, é um par, usa o bucket EstablishedLink folgado por default e não injeta relógio no `HandshakeRateLimiter`; portanto não demonstra disputa entre três peers, recusa por `RateLimit`, refill controlado, `PendingLimit = 0` nem recuperação sob saturação do bucket compartilhado.

Na perna de perda de msg2, P393 deve preservar essa sequência como controle e repeti-la dentro da fixture hub-spoke: depois do burst multi-peer, entregar novamente o msg1 admitido após o refill do mesmo bucket do hub, verificar que o handler classifica a repetição como `ResendRekeyMsg2`, comparar os bytes com o msg2 perdido e confirmar que o pending do responder não é substituído. A agenda `now_ms` do retry continua independente do relógio fake do bucket (P396). Os demais resultados multi-peer, perda de msg1 e cutover também seguem exigidos por P292-FIP-02.

## Escopo e estado

Revisão estática do source pinado; sem mudança no FIPS, código, dependências ou arquitetura. Nenhum teste/build executado. P292-FIP-02 permanece parcialmente coberto e não aprovado; Gate A00 e P35 continuam pendentes.
