# A00 P83 — alcance da replay window sob rekey FSP

Data: 11/12/2026.

## Objetivo, escopo e aceite

Determinar se os gatilhos de rekey FSP impedem o counter recebido de alcançar o alias de 32 bits descrito em P82. Leitura estática do FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`, rastreando defaults, validação da configuração, contador fornecido ao decisor de rekey e retenção do epoch anterior. Sem build, testes ou runtime.

Referências: [defaults do rekey](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/node.rs#L1132-L1175), [validação sem limite máximo](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/mod.rs#L1932-L1955), [snapshot FSP usa o contador de envio local](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/rekey.rs#L841-L884), [contador do snapshot vem do Noise send counter](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/session/mod.rs#L868-L878), [predicado de rekey por idade ou mensagens enviadas](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/proto/fsp/core.rs#L292-L304), [decrypt ainda tenta o epoch anterior](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/session/mod.rs#L1001-L1030), [cutover mantém o epoch atual em `previous`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/session/mod.rs#L1079-L1097), [nova sessão cria replay window vazia](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/session.rs#L48-L58), [P82](A00-P82-FIPS-REPLAY-WINDOW-32BIT-REVIEW-2026-12-11.md).

Esta nota trata especificamente do epoch FSP; o header/counter FMP e a posse da janela no decrypt worker Unix são rastreados em [P84](A00-P84-FIPS-REPLAY-WINDOW-LAYER-OWNERSHIP-REVIEW-2026-12-11.md).

## Evidências

- O default é `enabled = true`, `after_messages = 65.536` e `after_secs = 120`. O decisor FSP inicia novo handshake quando a idade efetiva da sessão vence **ou** quando o contador de envio local alcança o limite.
- O snapshot preenche `counter` com `entry.send_counter()`, que lê `NoiseSession::current_send_counter()`. O gatilho de mensagens não observa `highest_received_counter`; portanto, 65.536 envios locais não constituem teto para counters recebidos. O gatilho temporal pode iniciar um rekey, mas não rejeita um frame só por seu counter e não comprova que a nova sessão foi concluída antes de um limite recebido.
- A validação rejeita zero para `after_messages` e intervalos temporais incompatíveis com o jitter, mas declara que não há limite superior. Ela permite valores muito grandes (incluindo `u64::MAX`) para efetivamente desativar cada gatilho; `enabled = false` desativa o início local periódico.
- No cutover, a nova sessão passa a atual e a sessão anterior é mantida como `previous` para o drain. O decrypt continua tentando esse epoch antigo enquanto ele é retido, preservando também seu estado de replay. A sessão nova começa com uma `ReplayWindow` vazia.

## Resultado e limites

Os defaults reduzem a duração normal de um epoch: uma sessão ativa solicita rekey por idade ou depois de 65.536 **mensagens enviadas localmente**. Isso reduz a exposição usual, mas não prova um teto para o counter de entrada: o contador recebido não participa do predicado, o gatilho de tempo é uma solicitação de handshake e não um limite de decrypt, e a configuração pode desligar ou adiar os gatilhos. Um peer pode ainda iniciar rekey; a análise não presume que todas as sessões permaneçam sem rekey.

Assim, P82 permanece condicionalmente alcançável em 32-bit se frames autenticados do epoch atingirem counters altos e um frame antigo ainda for aceito nesse mesmo epoch — inclusive durante a retenção `previous`. Não há reprodução nem estimativa de throughput; não afirmo frequência sob defaults, impacto em runtime ou que uma configuração específica esteja em uso. O limite proposto é verificar a idade/range do counter recebido antes de convertê-lo para `usize`, independentemente da política de rekey. A00 segue pendente.
