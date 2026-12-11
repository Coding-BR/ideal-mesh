# A00 P64 — fila transport→Node e validação de capacidade no FIPS

Data: 11/12/2026.

## Objetivo, escopo e aceite

Objetivo: seguir a fila compartilhada que entrega pacotes de transports ao `rx_loop`, determinar sua política quando cheia e verificar se o tamanho configurado tem validação e orçamento por bytes.

Escopo: leitura estática do FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; tipo `PacketTx`, configuração `node.buffers.packet_channel`, `Node::start`, validação de configuração e readers UDP/TCP/Ethernet/BLE/SOCKS5. Referências: [tipo e construtor de canal](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/mod.rs#L45-L103), [configuração/default de buffers](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/node.rs#L1092-L1122), [validação da configuração](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/mod.rs#L1768-L2047), [validação no construtor `Node`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/mod.rs#L890-L895), [criação do canal no start](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/lifecycle/mod.rs#L1709-L1720), [envio UDP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/udp/mod.rs#L660-L675), [envio TCP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/tcp/mod.rs#L1204-L1218), [envio Ethernet](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/ethernet/mod.rs#L470-L484), [envio BLE](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/ble/mod.rs#L1333-L1348), [envio no pool SOCKS5](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/socks5/pool.rs#L265-L281) e [contrato de `tokio 1.53.1::mpsc::channel`](https://github.com/tokio-rs/tokio/blob/tokio-1.53.1/tokio/src/sync/mpsc/bounded.rs#L103-L138). Não foram executados build, testes ou runtime.

Aceite: distinguir limite por mensagens de limite em bytes, comportamento dos producers quando o canal enche e falhas de capacidade decorrentes de configuração local.

## Evidências

| Fronteira | Evidência | Conclusão limitada |
|---|---|---|
| Canal de transporte | `PacketTx` é `tokio::sync::mpsc::Sender<ReceivedPacket>`; `packet_channel(buffer)` constrói `tokio::sync::mpsc::channel(buffer)`. `ReceivedPacket.data` é `Vec<u8>`. | O canal é bounded por quantidade de mensagens, não por bytes totais retidos. |
| Capacidade padrão e configuração | `BuffersConfig.packet_channel` é `usize` e o default é 1024. `Node::start` usa o valor diretamente na criação do canal compartilhado. | No default, a fila do transport→Node comporta até 1024 mensagens; o teto em bytes depende do tamanho dos frames e não está expresso nesse knob. |
| Saturação | Readers UDP, TCP, Ethernet, BLE e SOCKS5 chamam `packet_tx.send(packet).await`. A API Tokio espera capacidade quando o canal bounded está cheio. | A pressão é propagada ao task do reader. Perda/retardo observado acima dele depende do transporte e do SO; não foi medido nesta revisão. |
| Validação do tamanho | `Config::validate` não verifica `node.buffers.packet_channel`; `Node::new` chama essa validação, e `Node::start` depois passa o número direto a `mpsc::channel`. Tokio 1.53.1 documenta panic quando a capacidade é zero ou excede o máximo do semáforo. | `packet_channel: 0` e valores acima do máximo permitido não viram `ConfigError`; podem fazer `Node::start` entrar em panic. Isso requer configuração local inválida, não um pacote remoto. |
| Relação com filas downstream | P63 encontrou worker→`rx_loop` em canal sem limite; P59 encontrou `TunTx` sem capacidade máxima. O canal transport→Node precede essas duas fronteiras e não altera seus tipos/capacidades. | O bounded channel inicial reduz retenção nessa etapa, mas não fecha o orçamento total da cadeia RX→TUN. |

## Resultado e classificação

**A fila comum transport→Node limita a quantidade de mensagens no default e readers aguardam capacidade; não há orçamento em bytes e a configuração da capacidade não valida os limites do Tokio.** Uma configuração local com capacidade zero ou acima do máximo permitido pode causar panic em `Node::start`. A conclusão de saturação operacional em cada transporte depende da interação entre reader, fila do kernel/socket e rede; não foi reproduzida.

Este limite de entrada não mitiga as filas downstream separadas registradas em P63 (worker→`rx_loop`) e P59 (mesh→TUN). Para o Ideal Mesh, a política de buffers deve ser expressa por bytes ao longo da cadeia e validar entradas configuráveis antes de iniciar threads/tasks.

## Limites e decisão

- Revisão estática somente no commit FIPS indicado; nenhuma alteração upstream.
- Não foram executados build, testes, fuzzing, benchmark ou runtime.
- O canal de loopback de testes e buffers internos de cada transporte não são abrangidos por este relatório.
- P65 amplia a verificação de capacidade para os outros canais configuráveis TUN e DNS: [canais configuráveis](A00-P65-FIPS-CONFIGURABLE-CHANNELS-REVIEW-2026-12-11.md).
- P66 verifica frames já lidos por readers TCP que aguardam `send().await` fora da contagem da fila: [retenção nos senders TCP](A00-P66-FIPS-TCP-SENDER-RETENTION-REVIEW-2026-12-11.md).
- Sem mudança de arquitetura: ADRs, snapshots e topologia mantidos.
