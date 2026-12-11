# A00 P61 — MTU no ingresso dos transports datagrama FIPS

Data: 11/12/2026.

## Objetivo, escopo e aceite

Objetivo: comparar o limite de MTU de entrada e de saída dos transports FIPS e verificar se UDP/Ethernet conseguem entregar ao caminho comum frames maiores que o MTU local configurado.

Escopo: leitura estática do FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; UDP, Ethernet, framing compartilhado por TCP/Tor/Nym/SOCKS5/BLE, validação comum FMP, sessão autenticada e relação com P60. Aceite: separar limite de envio, capacidade do buffer de recepção e checagem do campo FMP; estabelecer se o resultado amplia a condição de P60. Sem build, testes ou runtime.

Referências: [limite de envio e receive loop UDP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/udp/mod.rs#L445-L718), [MTU padrão UDP e configuração Ethernet](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/transport.rs#L36-L290), [configuração e receive loop Ethernet](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/ethernet/mod.rs#L140-L480), [framing com limite de MTU](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/framing.rs#L112-L180), [receive loop compartilhado SOCKS5/Tor/Nym](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/socks5/pool.rs#L203-L280), [BLE usando MTU de recepção](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/ble/mod.rs#L1333-L1355), [checagem de consistência do FMP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/rx_loop.rs#L600-L632), [despacho e fallback sem coordenadas](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/session.rs#L3023-L3045), [dispatch autenticado ao TUN](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/session.rs#L545-L740), [overhead IPv6 usado no exemplo](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/upper/icmp.rs#L91-L138), [configuração TUN default 1280](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/upper/config.rs#L10-L133), [P60 — writer não verifica `tun.mtu`](A00-P60-FIPS-TUN-INGRESS-MTU-REVIEW-2026-12-11.md).

## Evidências

| Transporte/fronteira | Evidência | Conclusão limitada |
|---|---|---|
| UDP — saída | `send_async` rejeita `data.len() > config.mtu()`. | O limite local está explícito para pacotes enviados. |
| UDP — entrada | O loop cria buffers de `mtu + 100` tanto no caminho batched Linux/macOS quanto no caminho `recv_from`; o pacote recebido é encaminhado sem comparação `len <= mtu`. | O código pode encaminhar datagrama completo acima do MTU UDP local até o limite do buffer; limites do socket, IP e plataforma não foram medidos. |
| Ethernet — saída | `send_async` rejeita dados acima de `effective_mtu` e acrescenta prefixo de três bytes `[tipo][comprimento]`. | O limite de saída é aplicado ao payload FMP, sem contar o prefixo Ethernet interno. |
| Ethernet — entrada | O loop aloca `effective_mtu + 100`; `data_payload` verifica se o comprimento declarado cabe no frame e remove padding, mas não compara esse comprimento com `effective_mtu`. | A camada FIPS não aplica o override local como limite de recepção. Considerando o prefixo de três bytes, a alocação comporta até `effective_mtu + 97` bytes de payload, limitado também pelo campo de comprimento `u16`. A interface física ainda pode limitar o frame antes do código. |
| TCP/Tor/Nym/SOCKS5/BLE | Os caminhos revistos chamam `read_fmp_packet` diretamente ou via `proxied_receive_loop`, passando o MTU local/de recepção; o framing rejeita payload estabelecido maior que `mtu - 32`. | Esses caminhos aplicam limite ao tamanho de frame na leitura, ao contrário dos dois loops de datagrama. Isso não substitui a checagem separada do MTU TUN local registrada em P60. |
| Parser FMP comum | `expected_payload_len` compara o campo declarado com o comprimento recebido menos cabeçalho/tag. O método recebe `phase` e `total`, não o MTU do transport; a checagem não limita `packet.data.len()` ao MTU local. | O controle detecta discordância de framing, não pacote maior que a configuração local do transport. |
| Sessão e TUN | Apenas após sessão estabelecida e decrypt FSP autenticado, o `DataPacket` da porta IPv6 é descomprimido e enviado a `tun_tx`; P60 registrou que o writer não guarda nem verifica `tun.mtu`. | A condição de entrega acima do MTU TUN exige peer autenticado; datagrama acima do limite que falha decrypt não chega ao TUN. |

## Cenário de limite e classificação

P61 amplia a evidência de P60 aos transports datagrama. Um exemplo estático: o receptor configura UDP com MTU 1280 (valor padrão) e aloca buffer de 1380 bytes; o peer usa UDP MTU 1380 e TUN de pelo menos 1303 bytes. Com overhead IPv6 FIPS de 77 bytes e sem coordenadas piggybackadas, um pacote IPv6 de 1303 bytes pode ocupar 1380 bytes no wire. Se entregue completo, passa pelo buffer e pela checagem de consistência FMP; após a autenticação de sessão pode chegar ao writer TUN local de MTU 1280, que não aplica esse limite. A disponibilidade do datagrama completo depende da rota e do SO.

**Lacuna condicional de limite de recepção nos datagramas, combinada à ausência de MTU local no writer TUN.** UDP e Ethernet impõem limite no envio, mas os readers usam buffer com 100 bytes adicionais e não recusam em código os pacotes que superam o MTU configurado. O efeito no TUN continua condicionado a peer autenticado, MTUs assimétricos e entrega integral pelo transporte/SO. Não foi reproduzida falha, descarte, erro de kernel ou impacto de disponibilidade; não há evidência de corrupção de memória nem de acesso ao TUN por remetente não autenticado. Sem CVSS.

Sugestão para upstream: documentar se a folga de recepção de 100 bytes é deliberada. Se for, definir o máximo aceito por transport e aplicar ainda um limite explícito de `tun.mtu` antes da fila de saída. Se não for, rejeitar no receive loop frames/datagramas acima do MTU configurado e registrar descarte com métrica limitada. Manter a política distinta para padding Ethernet e framing stream.

## Relação com o Ideal Mesh e próximos passos

A integração futura deve definir limites de recepção por transport e um limite comum no ingresso ao TUN. A política deve considerar MTUs assimétricos, o tamanho total depois de cada encapsulamento e a resposta/telemetria para pacote acima do limite local.

## Limites e decisão

- Revisão estática do commit FIPS indicado; nenhuma alteração upstream.
- Sem build, testes, fuzzing, benchmark ou runtime. Não foram testados os limites reais de UDP/IP, interface Ethernet, truncamento de datagramas ou comportamento TUN dos sistemas operacionais.
- TCP/Tor/Nym/SOCKS5/BLE foram classificados pelo framing comum lido; esta ficha aprofunda os readers UDP/Ethernet.
- P61 amplia P60; não foi atribuída severidade CVSS nem alterada a decisão A00.
- Sem mudança de arquitetura: ADRs, snapshots e topologia mantidos.
