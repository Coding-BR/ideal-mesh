# A00 P66 — frames retidos por readers TCP sob saturação no FIPS

Data: 11/12/2026.

## Objetivo e escopo

Complementar P64: verificar se a capacidade de `packet_channel` também cobre frames que readers TCP já leram, mas ainda aguardam para enviar, e se o timeout inbound libera a conexão nessa espera. Revisão estática do FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`. Referências: [capacidade compartilhada](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/node.rs#L1092-L1127), [leitura de frame e send no reader TCP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/tcp/mod.rs#L1142-L1222), [leitura limitada pelo MTU](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/framing.rs#L112-L182), [admissão por conexão inbound](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/tcp/mod.rs#L948-L1005), [criação do task por conexão](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/tcp/mod.rs#L1025-L1088), [precedência do cap inbound](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/tcp/mod.rs#L149-L180), [defaults TCP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/transport.rs#L356-L461), [validação geral da configuração](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/mod.rs#L1768-L2047) e [`Sender::send` no Tokio 1.53.1](https://docs.rs/tokio/1.53.1/tokio/sync/mpsc/struct.Sender.html#method.send). Nenhum build, teste ou runtime foi executado.

## Evidências

- `tcp_receive_loop` lê um frame completo em `Vec<u8>`, cria `ReceivedPacket` e chama `packet_tx.send(packet).await`. O loop só volta à leitura após esse envio terminar; enquanto aguarda capacidade, o future do send retém o pacote fora dos slots já contados pelo canal.
- O timeout inbound envolve `read_fmp_packet`. O envio ao canal ocorre depois desse timeout e não tem timeout próprio. Se `packet_channel` continuar sem capacidade, o reader permanece aguardando e sua conexão continua ocupando o slot inbound.
- Cada conexão TCP inbound recebe um task e a admissão é limitada por `max_inbound_connections` por instância. O default da configuração TCP é 256; na ausência do valor explícito, o transporte usa `node.limits.max_connections` (default 256). Um valor explícito por transporte prevalece. O comentário do código delimita esse cap ao accept bruto; o orçamento node-wide de handshakes atua depois. Não foi localizado teto operacional para esse campo em `Config::validate`.
- `read_fmp_packet` valida o frame established contra o MTU da conexão. O MTU TCP configurado por default é 1400 bytes; no Linux, o MTU derivado de `TCP_MAXSEG` só pode reduzi-lo. Como referência ilustrativa, uma única instância com defaults pode manter até 256 payloads de reader aguardando send, cerca de 350 KiB de dados de frame (`256 × 1400`), além de metadados/task. Esse cálculo não inclui os 1024 slots da fila, conexões outbound, outras instâncias TCP, buffers de socket ou RSS; não é medição de memória real.

## Resultado e limites

O limite de 1024 itens de `packet_channel` não representa, sozinho, o total de frames retidos na fronteira: conexões inbound podem carregar um frame cada enquanto os sends aguardam. O cap de conexões limita essa retenção por instância nos defaults; valores configurados e número de instâncias alteram o total. Quando a fila permanece cheia, além de reter o frame, o reader mantém ocupado o slot inbound, e o timeout de leitura não o libera.

O impacto é condicional a saturação ou atraso do `rx_loop`; não foi reproduzido. A revisão não estima buffers efetivos do kernel, não soma conexões outbound e não conclui crescimento de memória sem limite. Para uma integração própria, contabilizar mensagens pendentes nos producers e buffers por conexão no orçamento em bytes; definir teto agregado de conexões e política de cancelamento/timeouts para a espera do canal.

P67 detalha os limites de receive/send solicitados em cada socket TCP e suas diferenças entre configuração e uso efetivo do SO: [orçamento dos buffers TCP](A00-P67-FIPS-TCP-SOCKET-BUFFER-BUDGET-REVIEW-2026-12-11.md).
