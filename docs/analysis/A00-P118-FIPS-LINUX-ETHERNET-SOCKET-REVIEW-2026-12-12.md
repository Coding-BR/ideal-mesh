# A00 P118 — socket Ethernet Linux do FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** revisar a fronteira Linux AF_PACKET do transporte Ethernet, priorizada pelo inventário P109: criação e posse do FD, buffers de syscall, ioctl, limites, flags e teardown.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; `src/transport/ethernet/io_linux.rs`, wrappers em `io.rs`, chamadas em `ethernet/mod.rs` e uso de subprocesso em `gateway/net.rs`; perfil Linux. Leitura estática e leitura dos testes-fonte; nenhuma fonte upstream foi alterada. Sem build, teste, Miri, sanitizer, execução de subprocessos ou tráfego.

**Riscos do método:** não houve processo filho inspecionado para confirmar quais descritores recebeu; a herança decorre das flags do FD e da semântica de `exec`. Não foi usada interface de MTU acima de 65.535 ou com MTU 65.536. A configuração/deployment real do transporte não foi consultada.

**Interfaces e impacto:** AF_PACKET/SOCK_DGRAM, `sockaddr_ll`, `ifreq`, ioctl, `fcntl`, `setsockopt`, `recvfrom`/`sendto`, `OwnedFd` e transporte Ethernet assíncrono. Sem mudança de arquitetura, protocolo ou contrato do Ideal Mesh.

**Aceite:** seguir ownership em falha e sucesso; validar ponteiros/tamanhos das chamadas C; rastrear flags de FD até exec e lifecycle; verificar conversões de MTU/buffers; separar vazamento de descritor e perda condicional de recepção de falha de memória.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Ownership do FD | `socket(AF_PACKET, SOCK_DGRAM, protocol)` retorna FD; ele é imediatamente envolvido por `OwnedFd`. Falhas de lookup, bind ou `fcntl` devolvem erro e o guard fecha o FD. No sucesso, `into_raw_fd` transfere a posse para `PacketSocket`; `Drop` chama `close` uma vez. `AsyncFd` passa a possuir o `PacketSocket`. | Não foi encontrada dupla liberação, vazamento nos caminhos de erro revisados ou ponteiro de socket inválido. |
| Layout e duração FFI | `sockaddr_ll` e `ifreq` são locais tipados e alinhados, zerados antes de uso. Os ponteiros de `bind`, `sendto`, `recvfrom`, `setsockopt` e `ioctl` apontam para essas variáveis ou para buffers vivos durante a chamada síncrona. O nome de interface passa por `CString`; a cópia para `ifr_name` é limitada a `IFNAMSIZ - 1`. | Não foi encontrada leitura/escrita fora dos buffers examinados. `recvfrom` usa a capacidade recebida em `buf`; o parser Ethernet verifica se o comprimento declarado cabe no trecho copiado. |
| FD_CLOEXEC | A criação não usa `SOCK_CLOEXEC`. Os `fcntl` posteriores usam apenas `F_GETFL`/`F_SETFL` para ativar `O_NONBLOCK`; não há `F_SETFD`/`FD_CLOEXEC` no módulo. O FD fica no campo `RawFd` até `Drop`. O mesmo código-base tem subprocessos de sistema via `tokio::process::Command::new("ip")` no setup do gateway. | Se o processo abrir Ethernet e executar um subprocesso enquanto o socket estiver ativo, o FD sem close-on-exec pode permanecer aberto no filho. Não foi inspecionado um filho em execução nem demonstrado uso do socket pelo comando; o risco é herança local condicional, não gatilho remoto. |
| MTU e tamanhos | `get_if_mtu` lê `ifru_mtu` como `c_int` e faz `as u16`; `start_async` então aplica `saturating_sub(3)`. No Linux, `lo` costuma usar MTU 65.536; esse valor, se retornado, vira zero no narrowing. Os setters de buffer também convertem `usize` configurável em `c_int` com `as`, sem checagem explícita de faixa. | Interface com MTU acima de 65.535 pode gerar MTU efetivo incorreto; para 65.536 resulta em zero, sem rejeição explícita. Tamanho de buffer fora da faixa pode falhar em `setsockopt` ou virar outro valor representável. São condições locais de configuração/interface, sem escrita fora de limites. |
| Recepção e truncagem | `recv_from` usa `recvfrom` sem `MSG_TRUNC`; o loop aloca `mtu + 100` e encaminha somente `buf[..len]`. `data_payload` rejeita comprimento declarado acima dos bytes copiados. | Quando o MTU configurado for muito menor que o MTU real de entrada, um frame maior pode ser truncado sem indicação do tamanho original. Comprimento FMP maior que o prefixo disponível é rejeitado; o efeito esperado é perda/contagem de um frame truncado, sem overflow ou bypass demonstrado. Relaciona-se à lacuna geral de MTU de P61. |
| Testes-fonte | O módulo contém teste ignorado que repete falhas de interface/nome inválido e compara descritores abertos antes/depois. Não foi encontrado teste para CLOEXEC, herança em subprocesso, MTU acima de `u16::MAX`, truncagem ou faixa de tamanho de `setsockopt`. Os testes foram somente lidos. | Há cobertura fonte do cleanup em falhas de inicialização; as condições de herança e narrowing seguem sem teste. |

## Resultado e classificação

**Herança potencial de socket AF_PACKET por subprocesso.** O FD é criado sem `SOCK_CLOEXEC` nem configuração posterior de `FD_CLOEXEC`. Em Linux, descritores permanecem abertos após `execve` quando essa flag não está definida. O FIPS tem caminhos de produção que invocam `ip` por `tokio::process::Command`; se um deles executar enquanto o socket Ethernet estiver aberto no mesmo processo, o filho pode reter o socket de camada 2 até terminar e teria acesso ao descritor herdado. Não foi demonstrado que o helper o use ou que isso seja alcançável em um deployment específico. É um limite local de isolamento/posse do FD, não uma exploração remota confirmada. Recomenda-se criar com `SOCK_CLOEXEC` atomicamente.

**Narrowing de MTU sem validação.** O valor do ioctl pode ser truncado de `c_int` para `u16`; MTU 65.536 resulta em zero, e o transporte não rejeita esse resultado. Os tamanhos configuráveis de receive/send buffer também são convertidos para `c_int` sem `try_from`. Os efeitos dependem da interface/configuração e não indicam corrupção de memória. Recomenda-se conversão validada e erro explícito para valores não representáveis.

`recvfrom` não informa truncagem porque o caminho usa flags zero; o limite de comprimento no parser protege a slice, mas não recupera um frame cujo campo declarado ultrapassa o prefixo recebido. A revisão não encontrou discrepância de lifetime/alinhamento nos demais ponteiros do recorte.

## Limites e próximos passos

- Resultado restrito ao SHA e ao perfil Linux indicados; o socket BPF macOS e outros transportes não foram reabertos.
- Sem build, testes, Miri, sanitizer, processo filho, medição de MTU ou tráfego.
- Acrescentar `SOCK_CLOEXEC` à criação do FD; validar conversões para `u16`/`c_int`; considerar receber com `MSG_TRUNC` e rejeitar explicitamente frames truncados antes do parser.
- Matriz N/D, revisão humana, fallback e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [Socket AF_PACKET Linux no SHA auditado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/ethernet/io_linux.rs#L20-L215)
- [Setup Ethernet e buffer de recepção](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/ethernet/mod.rs#L135-L160)
- [Comandos `ip` pelo gateway](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/net.rs#L72-L104)
- [Linux man-pages: descritores mantidos através de execve sem FD_CLOEXEC](https://man7.org/linux/man-pages/man2/execve.2.html)
- [Rust Unix CommandExt: exec fecha descritores com CLOEXEC](https://doc.rust-lang.org/stable/std/os/unix/process/trait.CommandExt.html)
- [Linux man-pages: MSG_TRUNC em sockets AF_PACKET](https://man7.org/linux/man-pages/man2/recvfrom.2.html)
- [Loopback Linux com MTU de 64 KiB no código do kernel](https://github.com/torvalds/linux/blob/master/drivers/net/loopback.c)
- [P61 — MTU de ingresso datagrama](A00-P61-FIPS-DATAGRAM-INGRESS-MTU-REVIEW-2026-12-11.md)
- [P109 — inventário da superfície unsafe/FFI](A00-P109-FIPS-UNSAFE-FFI-SURFACE-INVENTORY-2026-12-12.md)
