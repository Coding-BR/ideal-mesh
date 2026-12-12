# A00 P113 — ancillary data e truncagem na recepção UDP Linux do FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** revisar buffers e flags de `recvmmsg`/ancillary data no caminho UDP Linux e seguir o comprimento recebido até o parser FMP.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; `src/transport/udp/io/linux.rs`, construção/adoção de socket em `io/unix.rs`, loop em `transport/udp/mod.rs`, validação em `node/dataplane/rx_loop.rs` e `proto/fmp/wire.rs`. Perfil Linux x86_64. Leitura estática apenas; nenhum build, teste, Miri, sanitizer, tráfego ou alteração upstream.

**Riscos do método:** endereço efetivo do buffer na stack e flags retornadas pelo kernel não foram medidos; não foi exercitado datagrama oversized, ancillary truncada nem socket adotado com opções adicionais.

**Interfaces e impacto:** `recvmmsg`, `mmsghdr`, `msghdr`, `cmsghdr`, `SO_RXQ_OVFL`, `MSG_TRUNC`/`MSG_CTRUNC` e entrada UDP para o dispatcher FMP. Sem mudança de arquitetura ou protocolo.

**Aceite:** verificar alinhamento antes de interpretar `cmsghdr`; seguir os comprimentos/flags retornados até o encaminhamento; identificar validações posteriores; separar condição condicional de UB de consequência remota não demonstrada.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Habilitação e buffers auxiliares | `UdpRawSocket::open` e `adopt` habilitam `SO_RXQ_OVFL`. No Linux, `CMSG_BUF_SIZE` é `CMSG_SPACE(4)` e `recv_batch` usa `[0u8; CMSG_BUF_SIZE]`, ligado apenas a `msgs[0]`. O parser percorre `CMSG_FIRSTHDR`/`CMSG_NXTHDR`, lê `cmsg_level/type` por dereference e copia o contador com `read_unaligned`. | O tamanho é calculado para um controle com payload `u32`, mas o tipo do storage declara alinhamento 1. O alinhamento do cabeçalho não é demonstrado pelo tipo. |
| Cabeçalho `cmsghdr` | `CMSG_FIRSTHDR` fornece o ponteiro inicial; `parse_drops` forma acesso tipado a `cmsghdr`. No perfil GNU/Linux x86_64, o cabeçalho inclui `size_t` e tem alinhamento natural 8; `read_unaligned` protege apenas a leitura do payload `u32`. | É a mesma classe de condição de alinhamento condicional documentada em P111, agora no caminho de recepção UDP Linux. O endereço real da variável de stack não foi medido; não há reprodução nem exploração confirmada. |
| `MSG_CTRUNC` | O código não consulta `msg_hdr.msg_flags`. Para sockets criados internamente, a única opção de ancillary localizada é `SO_RXQ_OVFL`, com espaço reservado para esse único cmsg. `adopt` recebe um socket já configurado e não limpa opções anteriores. | Não foi demonstrado truncamento no socket novo padrão. Um socket adotado pode conservar opções que produzam ancillary adicional; nesse caso, o contador pode faltar e a métrica voltar a zero. O impacto está em observabilidade/congestionamento, sem bypass demonstrado. |
| `MSG_TRUNC` e comprimento | `recvmmsg` recebe com flags de entrada `0`; o código copia `mmsghdr.msg_len` para `lens` e não verifica `msg_hdr.msg_flags`. O loop UDP trunca o `Vec` a esse comprimento e encaminha um `ReceivedPacket`. No Linux, a flag de saída `MSG_TRUNC` indica que bytes finais do datagrama foram descartados; sem a flag de entrada, o comprimento exposto corresponde aos bytes entregues ao buffer. | Um prefixo de datagrama maior que o buffer pode chegar à camada FMP sem a camada UDP sinalizar explicitamente truncagem. Não se encontrou escrita além dos buffers; o efeito de protocolo depende das validações seguintes. |
| Validação FMP posterior | `rx_loop` compara `payload_len` do prefixo com o comprimento do frame quando a fase tem relação fixa. `MSG1`/`MSG2` têm tamanhos wire exatos nos parsers; `ESTABLISHED` relaciona o comprimento ao cabeçalho/tag e segue para autenticação AEAD. | Os caminhos examinados rejeitam frames truncados incompatíveis com o tamanho declarado ou a estrutura. A leitura estática não demonstra aceitação de conteúdo inválido ou bypass; não houve teste de datagramas oversized. |
| Cobertura de teste-fonte | Existe teste-fonte de burst UDP que confere ordem e limites entre datagramas de 32 bytes. Ele não controla alinhamento do cmsg, `MSG_CTRUNC`, `MSG_TRUNC` ou socket adotado com ancillary extra. | O teste foi apenas lido; nenhum teste foi executado. |

## Resultado e classificação

**Potencial UB condicional por alinhamento do cabeçalho ancillary; sem gatilho medido.** `CMSG_SPACE(4)` calcula espaço, mas `[u8; CMSG_BUF_SIZE]` não expressa o alinhamento do `cmsghdr` que `parse_drops` acessa por referência tipada. A condição depende do endereço efetivo e da presença do cmsg; o perfil e o endereço não foram executados/medidos. Este é um local adicional da mesma classe anotada em P111, não evidência de um exploit independente.

**Truncagem de payload não sinalizada pela camada UDP.** Datagrama maior que o buffer pode ser encaminhado como prefixo, mas há validações de tamanho FMP e autenticação nos caminhos revisados. Isso não fecha validação dinâmica nem prova que toda configuração de pacote oversized é inofensiva. `MSG_CTRUNC` e `MSG_TRUNC` devem ser tratados explicitamente para não depender apenas das validações posteriores e para preservar métricas corretas.

Uma correção candidata para revisão upstream é armazenar ancillary bytes em storage com alinhamento explícito de `cmsghdr`, checar `msg_flags` por slot antes de aceitar os dados e dimensionar/definir política para opções preservadas no socket adotado. Nenhuma fonte externa foi modificada.

## Limites e próximos passos

- Checkout permaneceu fixado no SHA declarado; revisão estática das chamadas, arrays, caminho de adoção e parsers citados.
- Sem build, testes, Miri, UBSan, fuzzing, benchmark ou tráfego UDP.
- Perfil coberto: Linux x86_64. `recvmsg_x` macOS e demais alvos não foram revistos aqui.
- Medir alinhamento e exercitar buffers/flags em laboratório descartável; testar socket adotado com ancillary adicional e datagramas acima de `mtu + 100` antes de alterar qualquer avaliação de impacto.
- Matriz N/D, revisão humana e decisão de seleção permanecem pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [Recepção Linux `recvmmsg` e `parse_drops` no SHA auditado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/udp/io/linux.rs#L10-L130)
- [Adoção e configuração do socket UDP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/udp/io/unix.rs#L40-L185)
- [Buffer e encaminhamento no loop UDP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/udp/mod.rs#L591-L700)
- [Validação de comprimento antes do dispatch FMP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/rx_loop.rs#L540-L650)
- [`expected_payload_len` e wire parsers FMP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/proto/fmp/wire.rs#L250-L500)
- [Linux man-pages: `recvmmsg(2)`](https://man7.org/linux/man-pages/man2/recvmmsg.2.html)
- [Linux man-pages: sinalizadores de truncagem `recv(2)`](https://man7.org/linux/man-pages/man2/recv.2.html)
- [Linux man-pages: alinhamento e buffers ancillary `cmsg(3)`](https://man7.org/linux/man-pages/man3/cmsg.3.html)
- [P111 — parser DNS ancillary com lacuna análoga de alinhamento](A00-P111-FIPS-DNS-PKTINFO-ALIGNMENT-REVIEW-2026-12-12.md)
