# A00 P70 — limite e truncagem no receive UDP conectado do FIPS

Data: 11/12/2026.

## Objetivo, escopo e aceite

Determinar se o fast path UDP conectado preserva o limite derivado do MTU usado pelo socket wildcard e se detecta datagramas maiores que seu buffer. Revisão estática do FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`. **Interfaces afetadas:** `UdpConfig.mtu`, leitor do socket UDP conectado, `ReceivedPacket`/`packet_tx` e validação FMP subsequente. **Critérios de aceite:** comparar os tamanhos por caminho; identificar o tratamento de truncagem em Linux/macOS; separar comportamento provado no código de comportamento dependente do SO. Sem build, testes ou runtime.

Referências FIPS: [MTU UDP default e getter](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/transport.rs#L32-L136), [buffer e receive loop wildcard](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/udp/mod.rs#L593-L718), [ativação do socket por peer](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/connected_udp.rs#L122-L180), [buffer e encaminhamento do drain conectado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/udp/io/connected/drain.rs#L157-L265), [recvmmsg Linux](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/udp/io/connected/drain.rs#L361-L407), [recvmsg_x macOS](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/udp/io/macos.rs#L13-L94) e [checagem FMP comum](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/rx_loop.rs#L600-L632). Contratos consultados: [Linux `recvmsg(2)`](https://www.man7.org/linux/man-pages/man2/recvmsg.2.html), [Linux `recvmmsg(2)`](https://man7.org/linux/man-pages/man2/recvmmsg.2.html), [header XNU `socket.h`](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/sys/socket.h). P61 já descreve a ausência de comparação do MTU no caminho wildcard.

## Evidências

- `UdpConfig.mtu` é `u16`, com default 1280. O receive loop wildcard aloca `mtu + 100` bytes por datagrama; no default, 1380 bytes. P61 já identificou que esse loop não rejeita em código um frame completo acima do MTU local.
- O caminho connected-UDP não passa o MTU para o drain. `drain_loop` usa `BUF_SIZE = 1600` para todos os peers, move o buffer preenchido e encaminha o prefixo recebido ao mesmo `packet_tx`; não compara o tamanho com `UdpConfig.mtu`.
- Linux chama `recvmmsg` com `MSG_DONTWAIT`, guarda `msg_len` e ignora `msg_hdr.msg_flags`. A documentação Linux define `MSG_TRUNC` como indicação de que o restante do datagrama foi descartado por falta de buffer; o código não registra essa flag. Também não pede o tamanho original por `MSG_TRUNC` de entrada.
- macOS define `msg_flags` na estrutura `msghdr_x`, mas o wrapper `recvmsg_x_drain` copia apenas `msg_datalen` para `lens`. O código conectado não verifica `MSG_TRUNC`. A semântica real da chamada privada precisa de validação nos macOS suportados; nenhum runtime foi executado.
- O buffer conectado fixo cria duas divergências condicionais. No default, 1600 bytes são 220 bytes a mais que os 1380 do wildcard, ainda sem limite de MTU; se o MTU configurado superar 1500, o wildcard pode alocar mais que 1600 enquanto o conectado não consegue preservar um datagrama desse tamanho. O SO precisa entregar o datagrama ao socket conectado para essa diferença se manifestar.
- O pacote recebido ainda passa pelo parser FMP comum. Se o truncamento deixar o comprimento declarado inconsistente, esse parser pode rejeitá-lo; P70 não afirma que um pacote truncado é autenticado ou chega ao TUN, nem encontrou evidência de corrupção de memória.

## Resultado e limites

O receive fast path por peer não conserva o mesmo tamanho de recepção do socket wildcard: ele troca `mtu + 100` por um buffer fixo de 1600 bytes e não consome a indicação de truncagem exposta pelas estruturas das syscalls. Isso pode ampliar a folga sobre MTU no default e limitar datagramas válidos em configurações maiores. Descarte, sinalização efetiva por versão de SO, entrega ao FMP e impacto de rede não foram reproduzidos.

Para uma integração própria, derivar o buffer conectado do mesmo limite/configuração que o wildcard, definir um máximo de frame por caminho e rejeitar/contabilizar `MSG_TRUNC` antes de enfileirar. Validar o contrato de `recvmsg_x` nas versões macOS suportadas. P70 amplia P61 e complementa P68/P69; nenhuma alteração upstream, de protocolo ou arquitetura foi feita.
