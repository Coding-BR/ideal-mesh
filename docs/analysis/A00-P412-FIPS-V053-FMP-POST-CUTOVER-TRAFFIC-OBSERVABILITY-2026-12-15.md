# A00 P412 — observáveis pós-cutover de dados e heartbeat FMP

Data: 15/12/2026. Revisão estática do pin FIPS v0.5.3 `f4a5b4a8e61e340e6be7551608109a5c399f8353` para completar o critério de tráfego pós-cutover de P292-FIP-02. Nenhum teste, build ou tráfego foi executado.

## Objetivo, escopo e aceite

**Objetivo:** localizar os caminhos e as asserções existentes para provar dados autenticados e heartbeat após a recuperação multi-peer, separando cada sinal da conclusão de cutover/liveness.

**Escopo:** casos Node/FSP de tráfego pós-rekey, helper de heartbeat FMP, contadores de link/decriptação e despacho de heartbeat.

**Riscos:** aceitar que um heartbeat enviado prova liveness sem verificar recepção autenticada; ou que tráfego no sentido reverso sozinho diferencia ciclo de rekey concluído de link ainda na sessão antiga.

**Interfaces afetadas:** documentação do plano e da auditoria. Nenhuma API, código, dependência, ADR, snapshot ou arquitetura muda.

**Aceite:** especificar um conjunto de observações para cada par hub-spoke após cutover: estado/índices da sessão, dados exatos em ambas as direções e recepção autenticada de heartbeat nos dois sentidos.

## Caminhos existentes

**Dados FSP:** `Node::handle_tun_outbound` é usado por testes da crate; os receivers TUN recebem o plaintext decodificado. `rekey_cutover_preserves_data_plane` envia uma carga após o cutover e compara os bytes recebidos. Mais próximo da recuperação, `a_resent_rekey_msg1_draws_the_held_msg2_and_the_rekey_completes` envia datagramas distintos nos dois sentidos após recuperar o msg2 e verifica cada receiver, além de índices e promoção do responder. Esse teste é controle de par; não prova disputa/refill multi-peer.

**Heartbeat FMP:** `rekey_parity::heartbeat` chama `send_encrypted_link_message` com o tipo Heartbeat no frame link autenticado atual. Os testes entregam o pacote manualmente; verificam falhas de decriptação em zero e, no sentido de retorno, incremento de `link_stats().packets_recv`. A função de recepção só chama `record_recv` depois de `AEAD` bem-sucedida; depois o dispatcher aceita o tipo heartbeat. A fixture pode reutilizar o padrão ou chamar o mesmo método dentro dos testes da crate, sem depender do timer periódico de heartbeat.

## Refinamento de P292-FIP-02

Para cada A/B/C após a sua recuperação/cutover, combinar os sinais abaixo e capturar baseline por endpoint:

1. **Estado do protocolo:** confirmar índices atuais correspondentes, pending responder limpa depois da promoção autenticada, e nenhum rekey ainda em progresso. Para A, manter também a resposta `msg2` byte-idêntica e o snapshot da pending T0/T3 (P410/P411).
2. **Dados:** enviar uma carga IPv6 distinta em cada sentido via `handle_tun_outbound`; processar as filas; exigir que cada receiver TUN observe exatamente sua carga, sem perda ou payload extra. Isso demonstra continuidade útil pelo plano FSP.
3. **Heartbeat:** guardar `packets_recv` de cada endpoint; enviar um heartbeat autenticado em cada sentido e processar cada pacote; exigir delta +1 no receptor e `consecutive_decrypt_failures` == 0. Não inferir liveness somente porque o sender aceitou enviar o heartbeat.

O caso existente de forged `msg2` documenta uma sutileza: o tráfego reverso pode decodificar mesmo quando não diferencia o caminho em que o ciclo de rekey foi perdido. Portanto dados e heartbeat não substituem a comparação de índices/pending e a evidência de recuperação; são a validação pós-cutover. O envio de heartbeat direto verifica entrega de frame válido, não o agendamento periódico `check_link_heartbeats` nem liveness em WAN.

Fontes: [envio/recepção de dados após rekey](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/session.rs#L1215-L1340) · [`msg2` recuperado, dados nos dois sentidos e cutover](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/session.rs#L2031-L2140) · [helper de heartbeat](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/rekey_parity.rs#L50-L56) · [heartbeat nos dois sentidos](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/rekey_parity.rs#L625-L684) · [`AEAD` antes de link stats](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/encrypted.rs#L248-L333) · [despacho do heartbeat](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/dispatch.rs#L61-L65) · [P292-FIP-02](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md).

## Limites

Os exemplos e métricas estão localizados estaticamente; o teste multi-peer ainda não existe nem foi executado. P292-FIP-02 continua pendente de fixture com limiter compartilhado, refill/backoff e recuperação/cutover de A/B/C. P35 e Gate A00 permanecem pendentes. Sem alteração de candidato, nota, seleção, dependência, ADR, arquitetura ou snapshot.
