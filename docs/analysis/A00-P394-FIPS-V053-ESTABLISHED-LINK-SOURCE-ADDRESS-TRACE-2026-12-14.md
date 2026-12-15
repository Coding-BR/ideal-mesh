# A00 P394 — endereço de origem do peer ativo na fixture FMP (FIPS v0.5.3)

Data: 14/12/2026. Rechecagem estática da premissa de endereço usada pelo traço P393, no source FIPS v0.5.3 pinado em `f4a5b4a8e61e340e6be7551608109a5c399f8353`. Nenhum teste, build ou tráfego foi executado.

## Rastro no harness

`TestNode` mantém o endereço loopback próprio. Para cada aresta, `converge_nodes` chama `initiate_handshake(nodes, i, j)`. Nesse helper, a sessão outbound de `i` recebe `source_addr = nodes[j].addr` antes de enviar `msg1`; o seed transfere esse endereço para a máquina de handshake, que o repassa na promoção. Como P393 usa `(hub, spoke)` em cada aresta, o `current_addr` do peer visto pelo hub fica com o endereço loopback do spoke.

No outro lado do handshake, `handle_msg1` copia o `packet.remote_addr` para `conn_source_addr`; o loopback define esse campo como o endereço do remetente. Depois, `ActivePeer::current_addr()` expõe a origem guardada. Para cada rekey iniciado pelo spoke, o loopback volta a preencher `remote_addr` com o `my_addr` do spoke. Assim, no hub, `current_addr() == packet.remote_addr` e a classificação `is_established_link_msg1` retorna `EstablishedLink` pela busca no peer ativo. O setup também mantém `addr_to_link`, outro caminho válido de classificação.

Referências no pin: [harness e início do handshake](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/spanning_tree.rs#L108-L226), [topologia configurável e convergência](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/spanning_tree.rs#L836-L875), [propagação do seed para a máquina](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/mod.rs#L3065-L3104) · [campo `source_addr`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/mod.rs#L4268-L4316), [origem no loopback](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/loopback.rs#L93-L126), [captura da origem no `handle_msg1`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/handshake.rs#L724-L741) · [promoção](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/handshake.rs#L2184-L2264), [`ActivePeer::with_session` e `current_addr`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/peer/active.rs#L398-L418) · [acessor](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/peer/active.rs#L637-L651), [classificação e entrada do handler](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/handshake.rs#L371-L386) · [uso em `handle_msg1`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/handshake.rs#L584-L615).

## Consequência para P393

A fixture hub-spoke proposta em P393 satisfaz estaticamente a precondição de classificar cada msg1 de rekey como `EstablishedLink`; não é necessário semear endereços artificiais em `addr_to_link` para essa classificação. A fixture ainda deve observar a classe no ponto de admissão para detectar regressões e distinguir `RateLimit` de perda de pacote.

Este resultado cobre o transporte loopback do harness. Não demonstra equivalência ponta a ponta com UDP real, nomes DNS resolvidos para endereços numéricos, competição do bucket, refill, recusas, retries ou cutover. Esses pontos continuam sujeitos à execução controlada descrita em P393 e ao critério P292-FIP-02.

## Escopo e estado

Revisão exclusivamente estática do código pinado; nenhuma alteração no FIPS, dependência ou arquitetura. Nenhum teste/build executado. P292-FIP-02, seam test-only, Gate A00 e P35 continuam pendentes; notas e seleção não mudam.
