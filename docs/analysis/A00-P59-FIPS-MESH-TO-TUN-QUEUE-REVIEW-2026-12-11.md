# A00 P59 — fila mesh→TUN sem capacidade finita no FIPS

Data: 11/12/2026.

## Objetivo, escopo e aceite

Objetivo: seguir um pacote de sessão recebido até a fila que entrega dados ao TUN e verificar se essa fila limita memória ou aplica backpressure.

Escopo: FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; leitura estática do caminho de sessão, `TunTx`, escritores TUN, API de TUN pertencente ao embedder e configuração de buffers. Referências: [validação de sessão e decrypt FSP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/session.rs#L545-L604), [despacho DataPacket para TUN](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/session.rs#L706-L740), [tipo e criação de `TunTx`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/upper/tun.rs#L200-L210), [consumo no writer](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/upper/tun.rs#L530-L600), [buffer de TUN configurado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/node.rs#L1090-L1122), [canal TUN→Node](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/lifecycle/mod.rs#L2046-L2054), [TUN pertencente ao embedder](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/mod.rs#L3687-L3695). Não foram executados build, testes ou runtime.

Aceite: distinguir limite de fila de limite de pacotes e apontar qual nível de confiança consegue fornecer cada pacote.

## Evidências

| Área | Evidência | Conclusão limitada |
|---|---|---|
| Confiança do produtor | O caminho exige uma entrada de sessão em estado `Established` e a descriptografia autenticada por `fsp_trial_decrypt`. Depois de remover o cabeçalho interno, `DataPacket` com porta IPv6 chama `decompress_ipv6` e envia o vetor resultante por `tun_tx.send(packet)`. | O caminho não entrega dados de sessão não autenticados ao TUN. A fonte de pacotes relevante é um peer com sessão estabelecida e chave válida; a revisão não prova qual perfil ACL ou política de admissão estará configurado. |
| Fila de entrada do TUN | `TunTx` é `std::sync::mpsc::Sender<Vec<u8>>`; `create_writer` cria a contraparte com `mpsc::channel()` e o writer consome sequencialmente `for packet in self.rx`. A documentação Rust descreve `std::sync::mpsc::channel` como infinitamente buffered, sem limite de capacidade. [Documentação da fila](https://doc.rust-lang.org/std/sync/mpsc/index.html) | `send` não espera pela capacidade do writer nem recusa pacotes quando a fila cresce. Cada mensagem mantém um `Vec<u8>` alocado enquanto está pendente. |
| Configuração de capacidade | `node.buffers.tun_channel` documenta e configura somente a direção TUN→Node, usando `tokio::sync::mpsc::channel(tun_channel_size)`; o default é 1024 mensagens. Não há capacidade equivalente aplicada à direção mesh→TUN. | O knob chamado `tun_channel` não limita a fila P59; as duas direções usam tipos e configurações diferentes. |
| API TUN do embedder | `enable_app_owned_tun` também cria `std::sync::mpsc::channel()` e retorna seu `Receiver<Vec<u8>>` ao embedder, enquanto o `Sender` é usado pelo Node para pacotes mesh→app. | Um embedder que lê devagar ou deixa de consumir pode produzir o mesmo crescimento de fila com tráfego de uma sessão autenticada. |
| Condição de pressão | O produtor processa mensagens no caminho de RX; o writer consome em outro thread e, na modalidade app-owned, o embedder controla o ritmo de leitura. Não há limite por bytes, limite por mensagens ou política de descarte nessa fronteira. | Se a taxa recebida superar a taxa consumida por tempo suficiente, a fila pode reter memória crescente até afetar a disponibilidade. Isso não foi reproduzido; controles de transporte, congestionamento e recursos de SO não foram avaliados integralmente. |

## Resultado e classificação

**Risco condicional de esgotamento de memória por fila mesh→TUN sem limite, restrito a tráfego de peer autenticado.** O FIPS só chega a `tun_tx.send(packet)` depois da sessão estar estabelecida e do decrypt FSP passar; porém o envio usa uma fila `std::sync::mpsc::channel()` sem capacidade máxima. Se o peer produzir mais pacotes do que o writer TUN ou embedder consegue consumir, o Node acumula `Vec<u8>` pendentes sem backpressure nessa fronteira. A configuração `node.buffers.tun_channel` não mitiga esse sentido, pois limita o canal oposto.

Não é um caminho para um remetente não autenticado com base nesta evidência, nem uma exploração reproduzida. Taxa sustentável, tamanho máximo por pacote no transporte, duração necessária e impacto de eventuais limites de sessão/OS não foram medidos; não foi atribuída severidade CVSS.

Para eventual correção upstream, definir capacidade por mensagens e/ou bytes e comportamento de sobrecarga explícito (descarte contabilizado ou backpressure assíncrona), incluindo a API app-owned. A decisão deve preservar a responsividade do loop de RX e considerar isolamento por peer.

## Relação com o Ideal Mesh e próximos passos

O ADR-0004 exige limites de confiança explícitos e isolamento da fundação de rede. A integração do Ideal Mesh deve definir orçamento de memória por fila, tráfego máximo por peer e comportamento sob saturação; a API de TUN externa também precisa documentar a obrigação de consumir ou o limite de enfileiramento.

## Limites e decisão

- Revisão estática do commit FIPS indicado; nenhuma alteração upstream.
- Sem build, testes, fuzzing, benchmark ou runtime; sem medição de memória ou taxa de produção/consumo.
- Nenhuma conclusão sobre controle de fluxo completo do FSP ou sobre uma exploração remota sem credenciais válidas.
- Complemento P62: a revisão estática de MMP/ECN e dos rate limits não encontrou cota local de `DataPacket` autenticado, descarte por congestionamento ou backpressure para esta fila; ver [P62](A00-P62-FIPS-MMP-INGRESS-BACKPRESSURE-REVIEW-2026-12-11.md). Isso fecha somente essa lacuna de escopo, sem medir o comportamento de transportes, SO ou embedders.
- P63 registra outra fronteira independente: a fila worker→`rx_loop` não tem limite e pode reter os buffers recebidos antes do dispatch FSP. P59 continua restrito à fila final `TunTx`.
- Sem mudança de arquitetura: ADRs, snapshots e topologia mantidos.
