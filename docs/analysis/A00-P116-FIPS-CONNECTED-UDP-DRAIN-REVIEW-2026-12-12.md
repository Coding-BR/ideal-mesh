# A00 P116 — dreno UDP conectado do FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** revisar a fronteira Linux do socket UDP conectado por peer, seguindo criação/ownership do FD, o dreno recvmmsg, o limite de buffer e a saída do worker.

**Escopo:** FIPS v0.5.3 no commit f4a5b4a8e61e340e6be7551608109a5c399f8353; src/transport/udp/io/connected/{drain,fd,socket}.rs, src/node/dataplane/connected_udp.rs, src/node/dataplane/rx_loop.rs, src/config/transport.rs e src/transport/udp/mod.rs. Perfil Linux x86_64. Leitura estática de callpaths e testes-fonte; sem build, teste, Miri, sanitizer, tráfego, injeção de sinais ou alteração upstream.

**Riscos do método:** não houve reprodução de EINTR nem emissão de datagramas acima de 1.600 bytes. A consequência de truncagem foi seguida até o parser comum; configuração/deployment real não foi consultada.

**Interfaces e impacto:** socket UDP conectado, SO_REUSEPORT, pipe de cancelamento, poll, recvmmsg/mmsghdr/iovec, FMP e mtu configurável. Sem mudança de arquitetura ou protocolo Ideal Mesh.

**Aceite:** verificar ownership e duração dos ponteiros passados ao kernel; seguir erros do syscall até o lifecycle do worker; comparar o buffer com o limite de datagrama aceito; separar efeitos de liveness de falhas de memória/protocolo.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Ativação e demultiplexação | No Linux, connected UDP é habilitado por padrão; o tick considera peers com sessão Noise, transporte e endereço, e instala um socket UDP conectado e um PeerRecvDrain no peer. A criação usa SO_REUSEADDR/SO_REUSEPORT para compartilhar a porta do wildcard listener. | É um caminho de produção alcançável para sessões estabelecidas; o kernel pode direcionar a tupla do peer ao socket mais específico. O achado de liveness abaixo é por peer. |
| FD e ponteiros | open_connected_fd converte o resultado de socket em OwnedFd imediatamente; falhas posteriores fecham por RAII. SockAddr temporários vivem durante bind/connect. No recvmmsg, n é limitado por backing, lens e BATCH; iovec aponta para os buffers mutáveis e mmsghdr para iovec/sockaddr_storage locais mantidos até o retorno síncrono. | Não foi encontrada discrepância de lifetime, ownership ou limite dos arrays neste recorte. O perfil analisado não executa o caminho Darwin. |
| EINTR no receive | poll trata EINTR com continue. recvmmsg_drain usa MSG_DONTWAIT, transforma qualquer retorno negativo em io::Error e não repete EINTR. drain_loop repete apenas WouldBlock; outros erros encerram o thread. Não há monitor/restart: a ativação ignora um peer que já tenha connected_udp. | Se recvmmsg retornar EINTR, o worker de recepção pode terminar. O peer continua retendo o socket e a opção drain; a ativação periódica não cria outro worker enquanto o estado continuar presente. Como o socket conectado permanece aberto, a rota específica pode continuar desviando datagramas do wildcard listener sem um leitor ativo. É uma condição local de disponibilidade/liveness; não foi reproduzida nem ligada a um gatilho remoto. |
| Truncagem e MTU | O worker aloca 32 buffers fixos de 1.600 bytes. recvmmsg recebe com MSG_DONTWAIT, copia msg_len e não consulta msg_hdr.msg_flags. UdpConfig aceita mtu como u16 e o default é 1.280; o envio UDP limita data.len() ao MTU configurado. Não foi encontrada validação que limite o MTU efetivo a 1.600. | Com MTU configurado acima de 1.600, datagramas maiores podem chegar como prefixo truncado sem sinal explícito no caminho conectado. O process_packet compara o payload FMP declarado ao comprimento observado para as fases conhecidas e descarta divergências; portanto o efeito sustentado é perda de pacotes grandes, não escrita além do buffer ou bypass demonstrado. O default 1.280 fica abaixo do limite. |
| Cancelamento por self-pipe | Linux cria pipe2 com O_CLOEXEC/O_NONBLOCK. Drop publica stop, tenta escrever um byte, ignora o retorno e fecha o último escritor. O leitor verifica qualquer revents do pipe e, com stop ativo, sai. POLLHUP/EOF na leitura após fechar todos os escritores fornece também uma via de despertar se a escrita do byte falhar. | Não foi confirmada retenção permanente do worker por falha isolada da escrita de wakeup. O thread não é joined, por desenho para evitar bloquear o runtime; a saída depende de o worker voltar ao poll ou terminar o blocking_send. |
| Testes-fonte | drain_delivers_packets_to_packet_tx cobre datagramas pequenos e contagem; outro teste cobre a remoção de punch packet e um teste Linux consome SO_ERROR para evitar poll em spin. Não há caso encontrado de datagrama >1.600 bytes nem injeção de EINTR no recvmmsg. Os testes foram somente lidos. | Há cobertura de caminho normal e erro assíncrono de socket, mas não das duas condições acima. Nenhum teste foi executado nesta revisão. |

## Resultado e classificação

**Saída condicional do worker por EINTR em recvmmsg.** O wrapper devolve o erro e drain_loop encerra o thread para qualquer erro exceto WouldBlock. A instância do peer continua marcada com socket conectado, e o tick de ativação não a recria enquanto connected_udp estiver presente. Se o errno ocorrer, a recepção daquele peer pode parar até que o socket/estado seja removido ou substituído. Isso depende de interrupção local do syscall; não é exploração remota demonstrada.

**Limite de 1.600 bytes não derivado do MTU configurado.** Com MTU maior, um datagrama válido acima do buffer pode ser truncado; como flags não são verificadas, o worker encaminha o comprimento copiado. As validações FMP observadas rejeitam frames conhecidos quando o comprimento declarado diverge. O default UDP de 1.280 não atinge este limite. Não foi demonstrada corrupção de memória, autenticação ignorada ou efeito em datagramas dentro do limite.

A análise também examinou criação e fechamento do pipe de cancelamento. O fechamento do último escritor acorda poll com evento de hangup/EOF, então o byte ignorado não sustenta, por si só, um achado de leak. A resposta depende do leitor ainda estar no poll ou voltar a ele.

## Limites e próximos passos

- Resultado limitado ao SHA indicado, Linux x86_64 e caminhos listados.
- Sem build, testes, Miri, sanitizer, fuzzing, emissão de datagramas grandes ou injeção de sinais.
- FIPS_CONNECTED_UDP=0 desativa o caminho em Linux; a configuração real de runtime não foi consultada. No código auditado, o padrão é habilitado.
- Recomendação upstream: repetir EINTR no wrapper recvmmsg e tornar a saída inesperada observável/reiniciável ou remover o socket conectado do peer; alinhar a capacidade de receive ao máximo UDP efetivo e descartar/registrar MSG_TRUNC antes do parser.
- Adicionar casos controlados para EINTR, MTU configurado acima de 1.600, datagrama truncado e teardown com worker em poll/blocking_send.
- Matriz N/D, revisão humana, fallback e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [Dreno, poll, recvmmsg e cancelamento no SHA auditado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/udp/io/connected/drain.rs#L111-L409)
- [Criação do socket e ownership OwnedFd](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/udp/io/connected/fd.rs#L37-L136)
- [Ativação padrão e instalação por peer](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/connected_udp.rs#L41-L89)
- [Instalação do socket e drain no peer](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/connected_udp.rs#L143-L205)
- [Ativação periódica e default ligado no Linux](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/connected_udp.rs#L217-L225)
- [MTU UDP configurável e default](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/transport.rs#L35-L61)
- [Limite aplicado ao envio UDP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/udp/mod.rs#L453-L457)
- [Validação FMP após o receive](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/rx_loop.rs#L598-L629)
- [Linux man-pages: EINTR em recvmsg](https://man7.org/linux/man-pages/man2/recvmsg.2.html)
- [Linux man-pages: recvmmsg e retorno por lote](https://man7.org/linux/man-pages/man2/recvmmsg.2.html)
- [Linux man-pages: MSG_TRUNC e msg_flags](https://man7.org/linux/man-pages/man2/recvmsg.2.html)
- [Linux man-pages: eventos POLLHUP em poll](https://man7.org/linux/man-pages/man2/poll.2.html)
- [P113 — truncagem na recepção UDP wildcard](A00-P113-FIPS-LINUX-UDP-ANCILLARY-AND-TRUNCATION-REVIEW-2026-12-12.md)
- [P115 — EINTR nos sockets locais](A00-P115-FIPS-UNIX-SOCKET-EINTR-REVIEW-2026-12-12.md)
