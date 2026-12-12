# A00 P75 — espera de envio UDP assíncrono no Windows/FIPS

Data: 11/12/2026.

## Objetivo, escopo e aceite

Rastrear o envio FMP de UDP no Windows, onde o pool de encrypt workers Unix não existe, e verificar se um envio aguardando disponibilidade do socket pausa o loop RX que o iniciou. Revisão estática do FIPS v0.5.3, commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; o lockfile fixa Tokio 1.53.1. **Interfaces afetadas:** `send_encrypted_link_message_with_ce`, `Node::send_nowait`, `UdpTransport::send_async`, `AsyncUdpSocket::send_to` e `Node::run_rx_loop`. **Critérios de aceite:** seguir o fallback Windows até o syscall assíncrono e confirmar o contexto que o aguarda; limitar o resultado ao caso em que o socket não está pronto. Sem build, testes ou runtime.

Referências FIPS: [pool criado somente em Unix](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/lifecycle/mod.rs#L1873-L1898), [fast path Unix e fallback inline](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/mod.rs#L3895-L4072), [`send_nowait` aguarda `send_existing`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/mod.rs#L4102-L4120), [UDP roteia `send_existing` para `send_async`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/mod.rs#L790-L806), [`UdpTransport` aguarda `socket.send_to`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/udp/mod.rs#L444-L474), [wrapper Windows usa Tokio](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/udp/io/windows.rs#L176-L195), [branch de pacote aguarda `process_packet`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/rx_loop.rs#L223-L255), [Tokio 1.53.1 fixado no lockfile](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/Cargo.lock#L3589-L3592) e [Tokio 1.53.1 aguarda readiness de escrita em `send_to`](https://github.com/tokio-rs/tokio/blob/tokio-1.53.1/tokio/src/net/udp.rs#L1151-L1244).

## Evidências

- A chamada ao pool FMP está sob `#[cfg(unix)]`; o supervisor também só inicializa `EncryptWorkerPool` em Unix. No Windows, o caminho passa pelo fallback inline de `send_encrypted_link_message_with_ce`.
- Esse fallback cifra o pacote e chama `send_nowait(...).await`. A função encaminha `TransportHandle::send_existing`; para UDP, isso chama `UdpTransport::send_async`, que por sua vez aguarda `socket.send_to(...).await`.
- O wrapper Windows implementa `send_to` chamando `tokio::net::UdpSocket::send_to(...).await`. A dependência fixada em `Cargo.lock` é Tokio 1.53.1; a implementação do release usa `async_io(Interest::WRITABLE, ...)`, que fica pendente quando não pode concluir a escrita.
- O branch `packet` de `Node::run_rx_loop` executa `self.process_packet(p).await` dentro do corpo do `tokio::select!`. Os comentários de `send_nowait` também identificam tick/dial/forwarding como caminhos aguardados pelo RX.
- Nesse fallback Windows não há o `dispatch` fire-and-forget do worker Unix, nem a flag `drop_on_backpressure` usada nele. Não foi identificado deadline aplicado ao `send_to` nessa cadeia.

## Resultado e limites

Se o socket UDP não estiver pronto para escrita e o envio assíncrono permanecer pendente, o processamento do pacote que fez o envio continua suspenso no `await`; enquanto isso, o mesmo `run_rx_loop` não volta ao `select!` para atender seus demais branches. Isso pode atrasar outros pacotes, ticks e controles nesse loop no Windows. A espera cede a thread ao runtime Tokio, portanto o achado é head-of-line da tarefa RX, não bloqueio da thread do executor.

O código estático não estabelece a duração de pressão no socket, frequência em produção nem atraso observável; nenhum runtime foi executado. P75 distingue o fallback Windows dos workers Unix revisados em P73/P74: é uma espera assíncrona sem política por classe de pacote nessa chamada. Para uma integração própria, avaliar fila de egress limitada fora do RX ou orçamento/deadline para dados descartáveis, mantendo o tratamento de controle explícito; cobrir socket sem readiness antes da adoção. Sem alteração upstream, protocolo ou arquitetura no Ideal Mesh; A00 permanece pendente.
