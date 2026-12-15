# A00 P389 — counter alto e handshake após restart no FIPS v0.5.3

Data: 14/12/2026. Extensão estática de P292-FIP-04 para o caso em que o peer que reinicia começa um handshake novo, enquanto o outro lado mantém temporariamente a sessão antiga em drain. Source FIPS v0.5.3 no SHA `f4a5b4a8e61e340e6be7551608109a5c399f8353`. Nenhum teste/build executado.

## Fixture existente e diferença em relação ao rekey normal

`restarted_node` recria B com a mesma identidade e endereço de loopback, startup epoch novo e nenhum peer. `restart_revealed_by_our_rekey` dirige A a enviar msg1, B promove a chegada como link novo, A recebe msg2 numa pending de initiator e captura os primeiros frames estabelecidos de B para entrega após o cutover. Assim, a fixture cobre um handshake Noise novo após restart, e não só a troca bilateral de sessão do P388. [Recriação do Node](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/spanning_tree.rs#L79-L105) · [Handshake e frames retidos](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/rekey_parity.rs#L189-L280) · [teste atual de adoção pós-cutover](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/rekey_parity.rs#L282-L322).

## Extensão proposta

1. Antes de reiniciar B, enviar B→A um heartbeat legítimo de counter baixo `L` e guardar uma cópia do `ReceivedPacket`; processá-lo em A.
2. Definir `H = L + REPLAY_WINDOW_SIZE` (2048 no release), sem overflow. Semear o TX da sessão atual de B com H pelo seam `#[cfg(test)]` de P387; enviar heartbeat normal e processá-lo em A. Confirmar a janela corrente de A em H. Reentregar a cópia L agora e confirmar que a sessão antiga a rejeita, deixando H inalterado. O config da fixture fixa `after_messages = u64::MAX`, então o counter semeado não dispara o rekey por mensagens. [Configuração e gatilho temporal](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/rekey_parity.rs#L35-L53).
3. Recriar B com `restarted_node`, dirigir o handshake existente até A manter a pending e os frames estabelecidos novos retidos. Antes do cutover, confirmar que A ainda tem H na sessão antiga. Cortar para a pending: a sessão antiga deve aparecer como `previous_session` com H; a pending veio do handshake novo.
4. Entregar os frames retidos de B. Exigir que ao menos um frame novo seja autenticado e resete as falhas de decriptação em A; conferir que a sessão corrente tem highest abaixo de H e a sessão anterior ainda tem H. Depois, reentregar L: durante o drain, deve falhar na janela anterior e não alterar o highest corrente.

O teste precisa verificar o sucesso do primeiro frame novo pelos efeitos de decriptação/adopção, não só comparar `highest_received_counter()`: uma janela vazia também retorna zero. A sessão anterior deve ser inspecionada separadamente pelo accessor existente `previous_session()`. A decifragem do Node tenta a sessão corrente e a anterior; o cutover move a NoiseSession corrente para previous sem copiar sua janela para pending/nova. [Fallback RX corrente/anterior](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/encrypted.rs#L240-L280) · [acesso à sessão anterior](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/peer/active.rs#L1190-L1204) · [movimento de sessão no cutover](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/peer/active.rs#L1357-L1388).

Para permitir que os testes atuais mantenham sua configuração, o seam pode entrar num helper irmão ao `restart_revealed_by_our_rekey` ou ser fatorado em setup comum que aceite a sessão pareada antes do restart; não precisa mudar produção. O high counter é uma semente de regressão determinística, não prova de frequência natural nem impacto operacional.

## Limites

P389 especifica somente a sequência restart → handshake novo → drain anterior. O caso de rekey sem restart está em P388. Expiração do drain após seu prazo, reconnect posterior adicional, master (com tamanho de janela próprio), ARM32 e execução real continuam pendentes. Sem alteração de candidato, Gate A00 ou P35.
