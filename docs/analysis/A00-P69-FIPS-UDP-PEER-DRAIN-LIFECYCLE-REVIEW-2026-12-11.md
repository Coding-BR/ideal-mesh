# A00 P69 — memória e encerramento do drain UDP por peer no FIPS

Data: 11/12/2026.

## Objetivo e escopo

Seguir P68 no ciclo de vida do fast path UDP conectado: buffers de usuário por drain, envio ao canal transport→Node e liberação no roaming/remoção do peer. Revisão estática do FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`. Referências: [handles no `ActivePeer`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/peer/active.rs#L130-L145), [instalação e limpeza](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/peer/active.rs#L467-L505), [remoção do peer](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/dispatch.rs#L114-L118), [Drop do handle de drain](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/udp/io/connected/drain.rs#L111-L136), [batch e bloqueio no envio](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551609a5c399f8353/src/transport/udp/io/connected/drain.rs#L157-L159) e [`blocking_send`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551609a5c399f8353/src/transport/udp/io/connected/drain.rs#L254-L265), [canal e capacidade default](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551609a5c399f8353/src/config/node.rs#L1092-L1122), [limite default de peers](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551609a5c399f8353/src/config/node.rs#L18-L64), [limpeza por troca de endereço](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551609a5c399f8353/src/node/dataplane/encrypted.rs#L339-L346). Sem build, testes ou runtime.

## Evidências

- Cada drain cria um batch de 32 buffers de 1600 bytes: 51.200 bytes (50 KiB) de armazenamento de payload por thread, antes de metadados, stack, pacote em envio e buffers de socket. Com o default de 128 peers e o fast path ativo em todos, são 6,25 MiB nessas áreas de payload. É uma estimativa de alocações do código, não de RSS.
- Os pacotes do batch são enviados um a um por `packet_tx.blocking_send`. O canal é bounded por mensagens e compartilhado com ingressos de outros transports; P64 descreve esse limite e o comportamento sob saturação.
- O `PeerRecvDrain::drop` seta a flag, escreve no self-pipe e destaca a thread para evitar o deadlock documentado ao fazer `join` no runtime `current_thread`. O self-pipe acorda a espera em `poll`; não interrompe um `blocking_send` já esperando capacidade.
- Se o handle cair enquanto a thread espera capacidade, o pedido de parada só será observado quando o envio desbloquear e o loop voltar a verificar a flag, ou quando o canal fechar. Até a saída, a thread mantém seu `Arc<ConnectedPeerSocket>` e os buffers do batch. O fechamento do fd espera o último `Arc`, inclusive referências de jobs de envio já em voo.
- Troca de endereço chama a limpeza explícita; remoção terminal tira o `ActivePeer` do mapa e descarta seus handles. Esses caminhos pedem encerramento, mas não fornecem prazo máximo para a thread destacada terminar sob backpressure.

## Resultado e limites

No caso normal, o self-pipe encerra o drain parado em `poll`, e a remoção do peer libera os campos que o possuíam. Sob saturação, `blocking_send` cria um atraso condicional de cleanup: o sinal de parada não cancela a espera de capacidade. A revisão não prova uma thread ou fd permanentemente vazado; a latência depende do progresso do consumidor do canal ou do fechamento dele.

Para uma integração própria, considerar `try_send` com política explícita de descarte, ou um envio que possa ser cancelado pelo sinal de parada; também incluir os 50 KiB de batch por peer conectado no orçamento de memória de usuário. Reproduzir o caso de canal cheio durante roaming, remoção e shutdown exige teste/runtime, não executado nesta etapa. P69 complementa P64–P68; nenhuma alteração upstream ou de arquitetura foi feita.

P70 compara o buffer de 1600 bytes do drain com `mtu + 100` do wildcard e revisa a detecção de datagramas truncados: [limite e truncagem no receive UDP conectado](A00-P70-FIPS-CONNECTED-UDP-TRUNCATION-REVIEW-2026-12-11.md).
