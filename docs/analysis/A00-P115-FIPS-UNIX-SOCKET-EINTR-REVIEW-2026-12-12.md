# A00 P115 — interrupção por sinal nos sockets locais do FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** seguir os syscalls de socket do daemon FIPS nos pares SOCK_SEQPACKET e no handoff local para identificar como interrupções EINTR afetam fluxos, listeners e passagem de mensagens.

**Escopo:** FIPS v0.5.3 no commit f4a5b4a8e61e340e6be7551608109a5c399f8353; src/native/seqpacket.rs, fdpass.rs, client/mod.rs, mod.rs e src/node/handlers/native.rs. Perfil prioritário Linux x86_64. Leitura estática de callpaths e testes-fonte; sem build, teste, Miri, sanitizer, tráfego, injeção de sinais ou alteração upstream.

**Riscos do método:** não houve reprodução de EINTR nem inspeção do runtime de sinais/deployment. O resultado demonstra a resposta do código caso o syscall retorne EINTR; não mede a frequência nem identifica um sinal remoto capaz de produzir a condição.

**Interfaces e impacto:** socketpair AF_UNIX, SOCK_SEQPACKET, AsyncFd, recv/send/sendmsg, EINTR, EAGAIN, MSG_NOSIGNAL, SCM_RIGHTS e os canais de fluxo/listener. Sem mudança de arquitetura ou protocolo Ideal Mesh.

**Aceite:** comparar retries nos wrappers cliente e daemon; acompanhar cada erro até cleanup/saída do task; verificar limitações de mensagem vazia e truncagem; classificar apenas consequências condicionais sustentadas pelo código.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Criação e ownership | No Linux, pair cria AF_UNIX SOCK_SEQPACKET com SOCK_CLOEXEC. Os dois resultados viram OwnedFd antes de outros syscalls. Seqpacket::new marca o lado do daemon não bloqueante antes de registrá-lo no AsyncFd. | A posse fecha descritores em erro de setup e CLOEXEC é solicitado na criação; não foi identificada falha de ownership neste recorte. |
| Send/recv do daemon | Seqpacket::recv chama recv_once; recv_once trata ECONNRESET, mas deixa outros erros, inclusive EINTR, seguirem. Seqpacket::send chama send com MSG_NOSIGNAL e retorna erros que não sejam WouldBlock, sem repetir EINTR. Linux man-pages documenta EINTR para recv antes de dados disponíveis e send antes de qualquer dado ser transmitido. | O wrapper daemon não preserva uma operação interrompida como retry. Isso é uma condição de liveness/correção, não uma falha de memória. |
| Efeito no leitor de fluxo | drain trata qualquer Err de sock.recv como término: libera a entrada do fluxo e sai. Em sock.recv com EINTR, o fluxo pode ser fechado por uma interrupção transitória do syscall. | Uma interrupção observada nessa chamada pode encerrar uma conexão nativa ativa; nenhum teste-fonte injeta sinal nesse ponto. |
| Efeito no listener | watch converte qualquer Err de sock.recv em Next::Done e encerra o listener, liberando o registro da porta. | EINTR no leitor do socket local pode encerrar o listener; o efeito depende do syscall efetivamente retornar esse errno. |
| Efeito no writer | feed continua apenas para ENOBUFS; outros erros de sock.send encerram o task. Esse ramo não chama free nem sinaliza o leitor. | Se send retornar EINTR, o writer de dados mesh→cliente termina enquanto o caminho reader/registro não é liberado por este ramo. O estado posterior depende de outras mensagens e do fechamento do cliente. |
| Passagem local | fdpass::recv e o cliente FipsStream::send/recv têm loops que repetem EINTR. send_once/try_send usam sendmsg e não repetem. reply só repete WouldBlock; uma chegada hand_over trata o erro de try_send como falha de handoff e descarta a chegada/fluxo. | A política é inconsistente por callpath: algumas operações repetem a interrupção e outras a convertem em falha da operação. |
| Records e limites de payload | Linux SOCK_SEQPACKET mantém limites de mensagem. recv usa flags 0 e não expõe MSG_TRUNC. O leitor daemon usa MAX_DATAGRAM=65535, e handle_native_outbound rejeita payloads maiores que o max calculado para o caminho. FipsStream::send também verifica max_payload antes do syscall; FipsStream::recv documenta que um buffer menor perde o restante da mensagem. | Não foi demonstrado envio mesh de um prefixo acima do limite: o dispatch compara o comprimento recebido ao max e descarta excedentes. No cliente, truncagem por buffer pequeno é comportamento datagrama documentado. |
| EOF e vazio final | recv_once distingue HUP de datagrama vazio combinando poll e FIONREAD. Testes-fonte cobrem fechamento, vazio enquanto aberto, vazio seguido de payload após close e o vazio final que em Linux se confunde com EOF. | O último datagrama vazio imediatamente antes do fechamento continua indistinguível de EOF no SOCK_SEQPACKET Linux; é limitação conhecida e documentada, não um achado novo. Os testes foram apenas lidos. |

## Resultado e classificação

**Condição de disponibilidade/liveness por EINTR não repetido no daemon.** Se recv no leitor de fluxo retornar EINTR, drain executa o caminho de fechamento e libera o fluxo. Se recv no listener retornar EINTR, watch encerra a porta. Se send no feed retornar EINTR, o task de entrega ao cliente sai sem cleanup próprio. O socket client-side FipsStream e fdpass::recv repetem EINTR, mostrando a alternativa já usada no mesmo candidato. O código dos man-pages confirma que send/recv podem retornar esse errno antes de transferir dados; a revisão não reproduziu a condição nem atribui origem remota a ela.

O handoff sendmsg também não repete EINTR: a resposta RPC pode falhar, e uma chegada pode ser descartada pelo caminho de erro. Uma correção upstream candidata é repetir EINTR no wrapper de cada syscall e preservar os caminhos existentes para WouldBlock, erro permanente e cleanup.

Não foi confirmada corrupção de memória, bypass de autenticação ou exploração por peer remoto. A consequência é condicional a uma interrupção local do syscall e varia entre encerrar um fluxo/listener e perder o writer de uma direção.

## Limites e próximos passos

- Resultado limitado ao SHA FIPS indicado, perfil Linux x86_64 e callpaths listados.
- Sem build, testes, Miri, sanitizer, fuzzing, entrega UDP ou injeção de sinais.
- O teste-fonte existente cobre boundaries, fechamento e datagramas vazios, mas não EINTR nos syscalls internos.
- Revisão upstream: repetir EINTR em recv/send/sendmsg; adicionar casos controlados que confirmem que um fluxo/listener permanece ativo após interrupção e que o writer continua após retry.
- A limitação do datagrama vazio final em Linux permanece; eliminá-la exigiria framing que distinguisse EOF de payload zero.
- Matriz N/D, revisão humana, fallback e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [Criação, recv/send e detecção de EOF no SHA auditado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/seqpacket.rs#L74-L441)
- [Chamadas sendmsg/recvmsg da passagem de descritores](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/fdpass.rs#L47-L240)
- [Wrappers FipsStream que repetem EINTR](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/client/mod.rs#L448-L529)
- [Reader/writer de fluxo e listener](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/mod.rs#L939-L976)
- [Drain e feed do fluxo](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/mod.rs#L1210-L1305)
- [Limite de payload no dispatch native](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/native.rs#L100-L142)
- [Linux man-pages: EINTR em recv](https://man7.org/linux/man-pages/man2/recv.2.html)
- [Linux man-pages: EINTR e EMSGSIZE em send](https://man7.org/linux/man-pages/man2/send.2.html)
- [Linux man-pages: socketpair e SOCK_CLOEXEC](https://man7.org/linux/man-pages/man2/socketpair.2.html)
- [Linux man-pages: semântica de SOCK_SEQPACKET](https://man7.org/linux/man-pages/man7/unix.7.html)
- [P114 — posse e truncagem de SCM_RIGHTS](A00-P114-FIPS-UNIX-FD-PASSING-REVIEW-2026-12-12.md)
