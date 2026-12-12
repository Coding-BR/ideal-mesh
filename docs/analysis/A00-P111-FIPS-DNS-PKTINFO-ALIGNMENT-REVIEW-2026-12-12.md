# A00 P111 — alinhamento no parser DNS `IPV6_PKTINFO` do FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** revisar o limite Rust/libc que percorre ancillary data de `recvmsg` no responder DNS, no perfil Linux x86_64.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; `src/upper/dns.rs` (`recvmsg_with_pktinfo`, `extract_pktinfo_ifindex`, `is_mesh_interface_query`) e ativação de `IPV6_RECVPKTINFO` em `src/node/lifecycle/mod.rs`; `libc 0.2.189` conforme o `Cargo.lock` fixado. Revisão estática do buffer, retorno de `CMSG_FIRSTHDR`, dereference de `cmsghdr`, payload e flags. Nenhum arquivo upstream foi alterado. Sem build, teste, Miri, sanitizer, fuzzing ou execução.

**Riscos do método:** o endereço efetivo do buffer na stack, o código de máquina, os datagramas auxiliares recebidos e o comportamento em cada SO não foram observados. O achado sobre alinhamento é uma precondição não expressa pelo tipo, não uma medição de endereço desalinhado.

**Interfaces e impacto:** `recvmsg`, `msghdr`, `cmsghdr`, `IPV6_PKTINFO` e a decisão local de descartar consultas que chegam pela interface mesh. Nenhuma alteração ao protocolo Ideal Mesh.

**Aceite:** seguir a opção de socket até o parser; verificar a garantia de alinhamento do storage face ao contrato de `cmsghdr`; seguir `MSG_CTRUNC` até a decisão de filtro; registrar condições e limites sem alegar exploração.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Ativação e fluxo | `Node::bind_dns_socket` habilita `IPV6_RECVPKTINFO` em socket IPv6 Unix. `recvmsg_with_pktinfo` entrega o `msghdr` a `extract_pktinfo_ifindex`; o responder descarta consulta se o ifindex recebido coincide com o da mesh. O comentário do código relaciona esse filtro a impedir probing de aliases do arquivo hosts por peers na malha. | Ancillary parsing ocorre no caminho normal de pacotes DNS recebidos e determina a aplicação desse filtro. Não foi observado tráfego nem configuração de deployment. |
| Alinhamento do storage | O receptor declara `let mut cmsg_buf = [0u8; 128]`, cujo tipo só garante alinhamento de 1, e passa seu endereço em `msg.msg_control`. Em `libc 0.2.189` para Linux, `CMSG_FIRSTHDR` retorna `msg_control.cast()` quando há bytes suficientes; o parser então cria `&*cmsg_ptr`, uma referência Rust a `cmsghdr`. No alvo x86_64, `cmsghdr` contém `size_t` e tem alinhamento natural de 8 bytes. | O tipo do buffer não prova o alinhamento exigido quando o ponteiro é interpretado como `cmsghdr`. Se a alocação local estiver desalinhada, formar/dereferenciar essa referência é comportamento indefinido em Rust. O endereço efetivo não foi medido; não há reprodução ou exploração confirmada. |
| Payload `in6_pktinfo` | Depois de reconhecer level/type, o código usa `read_unaligned` para copiar `in6_pktinfo` de `CMSG_DATA`. O envio correspondente usa `[u64; 8]`, com alinhamento explícito suficiente para `cmsghdr`; o buffer de recepção não adota essa garantia. | O payload é tratado sem exigir seu próprio alinhamento; isso não corrige o alinhamento do cabeçalho que é lido antes. |
| `MSG_CTRUNC` e fail-open | `recvmsg_with_pktinfo` não consulta `msg.msg_flags`. Se o parser não encontrar PKTINFO, retorna `None`; `is_mesh_interface_query(None, Some(mesh))` retorna `false`, então a consulta não é descartada por esse filtro. O socket ativa `IPV6_RECVPKTINFO` e a fonte usa buffer de 128 bytes para um cmsg descrito como ~36 bytes. Não foi localizada outra opção de socket que habilite ancillary data adicional neste caminho. | Há uma rota fail-open se a informação estiver ausente/truncada, mas a leitura estática não encontrou condição atual que force truncagem desse único cmsg. Não se afirma bypass remoto demonstrado. |
| Testes existentes no código | Há testes-fonte para receber o ifindex de loopback e para a semântica fail-open quando o índice é desconhecido. O teste não controla/altera o alinhamento do buffer nem verifica tratamento de `MSG_CTRUNC`. | São apenas casos declarados no código; nenhum teste foi executado nesta revisão. |

## Resultado e classificação

**Lacuna condicional de soundness/alinhamento no parser próprio.** O buffer de controle não declara o alinhamento de `cmsghdr`, enquanto o fluxo transforma o ponteiro retornado por `CMSG_FIRSTHDR` em referência Rust. A condição de UB depende do endereço real escolhido para a variável local; esse endereço não foi medido e o achado não demonstra crash, corrupção observada ou exploração remota.

Há também uma lacuna defensiva separada: `MSG_CTRUNC` não é examinado e informação de interface ausente leva ao comportamento fail-open declarado. Como o perfil atual ativa PKTINFO e reserva 128 bytes para esse controle, não foi estabelecido um gatilho para truncagem nesse socket.

Uma correção candidata para revisão upstream é armazenar o buffer em um tipo com `#[repr(align(8))]` ou em palavras `u64` e só então passá-lo como bytes; manter um check explícito de `MSG_CTRUNC` antes de aceitar a ausência de ifindex. A compatibilidade, o tratamento de truncagem e qualquer correção precisam ser confirmados pelo mantenedor e validados em Linux, sem esta revisão alterar o código externo.

## Limites e próximos passos

- O checkout FIPS ficou limpo e fixado no SHA declarado; `libc 0.2.189` foi lido na fonte de registry correspondente ao lockfile.
- Não houve build, teste, Miri, UBSan, fuzzing, benchmark ou tráfego DNS.
- Não foram revisados os caminhos cmsg do FreeBSD/macOS/Android, outras ancillary options, o código de máquina ou o endereço da stack.
- Revisar e corrigir a garantia de alinhamento; definir política explícita para truncagem/ausência de PKTINFO; então avaliar teste em bancada Linux com buffers controlados e interop por alvo.
- Matriz N/D, revisão humana e decisão com fallback pendentes; gate A00 PENDENTE.
- Sem mudança arquitetural; snapshots e ADRs mantidos.

## Fontes fixadas

- [Parser e buffer FIPS no SHA auditado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/upper/dns.rs#L650-L700)
- [Filtro de interface mesh no FIPS](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/upper/dns.rs#L343-L410)
- [Ativação de `IPV6_RECVPKTINFO`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/lifecycle/mod.rs#L2332-L2375)
- [`CMSG_FIRSTHDR` em `libc 0.2.189`](https://github.com/rust-lang/libc/blob/0.2.189/src/unix/linux_like/mod.rs#L1765-L1784)
- [`cmsghdr` no alvo GNU/Linux](https://github.com/rust-lang/libc/blob/0.2.189/src/unix/linux_like/linux/gnu/mod.rs#L78-L82)
- [Linux man-pages: sequência e alinhamento dos control messages](https://man7.org/linux/man-pages/man3/CMSG_DATA.3.html)
