# A00 P110 — socket Netlink próprio do gateway FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** examinar as chamadas `unsafe` próprias usadas pelo caminho Linux do gateway FIPS para enviar um batch nftables e receber sua confirmação.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; leitura estática de `src/gateway/nat.rs`, principalmente `set_int_opt`, `recv_buffer_len`, `open_batch_socket`, `send_batch`, `nl_headers` e `AckReader`. O perfil de referência é Linux x86_64 de P25. A revisão cobre os nove usos `unsafe` encontrados nesse arquivo e os checks de tamanho/parsing imediatamente ligados a eles; `rustables::Batch::send` no caminho de cleanup continua no escopo separado de P57. Nenhum arquivo upstream foi alterado. Sem build, teste, benchmark, Miri, sanitizer ou syscall executada.

**Riscos do método:** leitura estática não observa o kernel, o estado de capabilities, os valores reais de alocação nem datagramas de resposta. Não demonstra a configuração efetiva do host nem substitui uma revisão de todas as regras nftables ou da dependência `rustables`.

**Interfaces e impacto:** socket Linux `AF_NETLINK/NETLINK_NETFILTER`, ponteiros para opções/endereços, buffers de lote e resposta e parser de confirmações. Sem mudança de contrato Ideal Mesh ou arquitetura.

**Aceite:** verificar vida útil e tamanho dos ponteiros passados ao libc; posse do FD; limites antes de enviar/parsear; tratamento de truncagem; separar o código próprio do risco da dependência.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Opções de socket | `set_int_opt` passa endereço de um `c_int` e `size_of::<c_int>()`; `SO_RCVTIMEO` passa um `timeval` local e seu tamanho. O kernel consome esses ponteiros durante a chamada síncrona. | Tipos, tamanhos e vida útil observados são compatíveis com as chamadas libc. Não foi executado kernel Linux. |
| Criação e posse do FD | `socket(AF_NETLINK, SOCK_RAW \| SOCK_CLOEXEC, NETLINK_NETFILTER)` verifica retorno negativo antes de `OwnedFd::from_raw_fd`; o descritor novo é entregue uma vez ao RAII. O endereço é `sockaddr_nl` zeroado com `nl_family` definido e tamanho explícito no `bind`. | Não foi identificada duplicação de ownership ou ponteiro fora do objeto nesse caminho. `CLOEXEC` é pedido na criação; o resultado no host não foi medido. |
| Limite e envio | `check_admissible` recusa batches acima de `2 * MAX_SNDBUF - 32`; `sndbuf_for` converte por saturação e limita o valor a `MAX_SNDBUF` antes do `c_int`. `send_batch` só envia após essa checagem, usa `bytes.as_ptr()` com `bytes.len()` e compara o total retornado. Para o alvo Linux 64-bit, o teto também fica abaixo de `SSIZE_MAX`. | Os tamanhos examinados não exigem narrowing para o argumento de comprimento de `send` e permanecem dentro dos limites explicitamente calculados. O comportamento de `SO_SNDBUFFORCE`/fallback depende de capabilities e do kernel, não observado aqui. |
| Recepção e truncagem | A resposta é lida para um `Vec<u8>` vivo durante `recv`. O código usa `MSG_TRUNC`, converte o retorno não negativo e rejeita `got > buf.len()` antes de expor os bytes ao parser. A documentação Linux descreve que, para Netlink, esse flag permite obter o tamanho real mesmo quando o datagrama excede o buffer. | O caminho não faz slice além do buffer quando a resposta é maior; sinaliza a truncagem como erro. Isso não prova a dimensão máxima de resposta de cada kernel suportado. |
| Parser do ACK | `nl_headers` exige cabeçalho mínimo e `nlmsg_len` dentro dos bytes restantes antes de criar `NlHeader`; payloads são slices Rust. `AckReader::feed` exige ao menos quatro bytes antes de ler o campo de erro do `NLMSG_ERROR`. No alvo 64-bit, o comprimento wire é `u32`, cabe no `usize`, e o arredondamento Netlink por quatro não transborda. | Não foi identificada leitura fora dos slices nas rotas examinadas. A ordem/semântica de todas as respostas Netlink e a possibilidade de injeção por outros processos locais não foram demonstradas. |
| Fronteira de dependência | O rebuild usa o caminho próprio `send_batch`; o cleanup ainda chama `Batch::send` de `rustables`. P57 relata separadamente casts `unsafe` sobre buffers de bytes sem garantia de alinhamento na dependência. | A leitura favorável deste socket próprio não elimina nem reduz a condição de alinhamento registrada em P57. |

## Resultado e classificação

**Revisão estática estreita do socket Netlink próprio; nenhuma discrepância de memória confirmada neste recorte.** Nos nove usos `unsafe` de `src/gateway/nat.rs`, os ponteiros e comprimentos lidos neste caminho correspondem aos objetos vivos, o descritor tem transferência única de propriedade, e o retorno de recepção é limitado antes do parsing. Não há base nesta revisão para chamar o candidato seguro: o resultado só se aplica ao caminho próprio de rebuild e às condições escritas na tabela.

P57 continua separado e relevante: `rustables` mantém uma condição potencial de desalinhamento em seus casts de bytes. O cleanup através dessa dependência, outras plataformas, outros módulos `unsafe`, resposta do kernel, capabilities e execução efetiva não foram verificados por P110.

## Limites e próximos passos

- Checkout upstream permaneceu limpo e fixado no SHA declarado; nenhum script/código upstream foi executado.
- Sem build, testes, Miri, UBSan, fuzzing, benchmark, alteração de firewall ou chamada real de socket.
- Fallback `SO_SNDBUF`, timeout e resposta oversized não foram exercitados; sem conclusão sobre comportamento operacional no host.
- Próximo recorte sugerido: parser de mensagens auxiliares em `src/upper/dns.rs` e filas/buffers do transporte Linux, mantendo P57 como risco transitivo independente.
- Matriz N/D, revisão humana e decisão com fallback pendentes; gate A00 PENDENTE.
- Sem mudança arquitetural; snapshots e ADRs mantidos.

## Fontes fixadas

- [Fonte FIPS `nat.rs` no SHA auditado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs)
- [`MSG_TRUNC` em Netlink — Linux man-pages](https://man7.org/linux/man-pages/man2/recv.2.html)
- [P57 — alinhamento Netlink na dependência `rustables`](A00-P57-FIPS-RUSTABLES-NETLINK-ALIGNMENT-REVIEW-2026-12-11.md)
