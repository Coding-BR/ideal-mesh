# A00 P395 — caminho do rekey pelo endereço ativo (FIPS v0.5.3)

Data: 14/12/2026. Rastreio estático da etapa de envio que completa a premissa de endereço da fixture P393, no source FIPS v0.5.3 pinado em `f4a5b4a8e61e340e6be7551608109a5c399f8353`. Nenhum teste, build ou tráfego foi executado.

## Caminho do rekey no spoke

`check_rekey` transforma o gatilho de tempo/mensagens em `ConnAction::InitiateRekey` e chama `initiate_rekey` para o peer ativo. Essa função obtém do `ActivePeer` o `transport_id` e `current_addr`, e passa esse endereço como destino ao `send_nowait` para enviar o msg1 pela conexão existente. A repetição segue o mesmo princípio: `resend_pending_rekeys` lê `transport_id` e `current_addr` do peer e usa ambos no envio.

Na estrela de P393, cada spoke tem apenas o hub como peer ativo. Ao backdatear o peer do hub e chamar `check_rekey` em cada spoke, o msg1 resultante é enviado ao endereço atualmente associado ao hub. No transporte loopback, o pacote que chega ao destino recebe `remote_addr = my_addr` do remetente. Com P394, o hub já tem o endereço do spoke em `ActivePeer.current_addr` desde a promoção inicial; a origem do msg1 de rekey coincide com esse valor e a classificação do handler é `EstablishedLink`.

Referências no pin: [decisão de rekey em `check_rekey`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/rekey.rs#L148-L200), [destino e envio de msg1 em `initiate_rekey`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/rekey.rs#L414-L485), [endereço do retry](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/rekey.rs#L511-L590), [origem reportada pelo loopback](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/loopback.rs#L93-L126), [origem ativa e classificação — P394](A00-P394-FIPS-V053-ESTABLISHED-LINK-SOURCE-ADDRESS-TRACE-2026-12-14.md).

## Consequência para P393

O cenário proposto não depende só do comportamento abstrato do transport: o próprio caminho de rekey busca o endereço atual do peer ativo antes de enviar. A sequência estática completa para a fixture é: promoção associa o endereço do spoke no hub; `check_rekey` no spoke decide iniciar; `initiate_rekey` envia para o endereço do hub; loopback entrega ao hub usando como origem o endereço próprio do spoke; `is_established_link_msg1` reconhece o peer ativo.

Isso sustenta a classe da fixture no harness loopback, mas não executa a disputa do bucket, não mede refill/recusas nem comprova UDP real. Os critérios de recuperação, retry e cutover de P292-FIP-02 permanecem pendentes.

## Escopo e estado

Revisão estática do código pinado; sem alteração upstream, dependências ou arquitetura. Nenhum teste/build executado. Gate A00 e P35 continuam pendentes; notas e seleção não mudam.
