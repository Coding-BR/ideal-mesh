# A00 P67 — buffers de socket TCP e orçamento por conexão no FIPS

Data: 11/12/2026.

## Objetivo e escopo

Complementar P66 com o tamanho dos buffers do SO configurados em cada socket TCP e verificar se o FIPS converte esses parâmetros em um orçamento agregado. Revisão estática do FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`, com `socket2` 0.6.5 conforme `Cargo.lock`. Referências: [defaults e tipos de configuração TCP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/transport.rs#L356-L461), [parâmetros passados ao accept loop](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/tcp/mod.rs#L222-L237), [aplicação dos buffers aos sockets aceitos](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/tcp/mod.rs#L1008-L1029), [setters de socket2 no TCP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/tcp/mod.rs#L1318-L1362), [cap de conexões inbound](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/tcp/mod.rs#L948-L1005), [validação geral de configuração](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/mod.rs#L1768-L2047), [`socket2 0.6.5` narrowing para `c_int`](https://docs.rs/crate/socket2/0.6.5/source/src/socket.rs#L3564-L3647) e [semântica Linux de `SO_RCVBUF`/`SO_SNDBUF`](https://man7.org/linux/man-pages/man7/socket.7.html). Sem build, testes ou medições de runtime.

## Evidências

O `Cargo.lock` fixa `socket2 0.6.5` ([entrada fixada](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/Cargo.lock#L3265-L3269)). O caminho de conexão outbound também chama os setters de buffer ([`connect`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/tcp/mod.rs#L478-L515)).

- `TcpConfig.recv_buf_size` e `send_buf_size` são `Option<usize>`; o default de cada um é 2 MiB. O transporte passa os dois valores ao accept loop e aplica `set_recv_buffer_size`/`set_send_buffer_size` a cada socket inbound aceito. Os mesmos tamanhos também são configurados no caminho outbound.
- O limite padrão de conexões inbound é 256 por instância TCP. Se todos os slots de uma instância forem usados, os valores configurados somam nominalmente até 1 GiB de limites de buffer solicitados (`(2 MiB receive + 2 MiB send) × 256`). Esse cálculo é a soma dos parâmetros da aplicação; não é memória alocada, RSS, nem limite observado. Ele exclui conexões outbound e instâncias TCP adicionais.
- Em Linux, `SO_RCVBUF` e `SO_SNDBUF` tratam o argumento como tamanho máximo, duplicam o valor informado e limitam o resultado por `rmem_max`/`wmem_max` do host. Logo, os 2 MiB da configuração não provam o tamanho efetivo disponível nem a memória efetivamente consumida. Outros sistemas operacionais não foram caracterizados nesta revisão.
- `Config::validate` não verifica `recv_buf_size` nem `send_buf_size`. Em `socket2 0.6.5`, os setters aceitam `usize` e convertem para `c_int` com `as`; valores acima da faixa representável podem ser truncados antes de chegar ao SO, resultando em configuração efetiva diferente ou erro dependente da plataforma. Não foi tentada reprodução.
- Se o SO rejeitar um setter no socket aceito, `configure_accepted_socket` retorna erro, o accept loop registra falha e descarta a conexão. A revisão não encontrou consulta posterior a `getsockopt` para confirmar os valores efetivos.

## Resultado e limites

O default configura limites de buffers por socket, mas o total solicitado cresce com o número de conexões e instâncias. O número “1 GiB” é somente uma soma nominal dos dois parâmetros padrão por 256 conexões inbound de uma instância; não representa reserva ou consumo real do kernel. A ausência de validação também deixa configurações `usize` fora da faixa de `c_int` serem repassadas à biblioteca.

Para uma integração própria, definir orçamento agregado de sockets por instância e por nó; validar tamanhos dentro da faixa representável antes dos setters; e, nos alvos suportados, consultar e registrar os valores efetivos retornados pelo SO. Condição de pressão de memória, limites do kernel, comportamento por plataforma e configurações oversized não foram reproduzidos. Nenhuma alteração upstream ou de arquitetura foi feita.

P68 estende o cálculo aos sockets UDP conectados por peer e compara os knobs Ethernet Linux/macOS: [buffers UDP por peer e diferenças Ethernet](A00-P68-FIPS-UDP-PEER-SOCKET-BUFFER-BUDGET-REVIEW-2026-12-11.md).
