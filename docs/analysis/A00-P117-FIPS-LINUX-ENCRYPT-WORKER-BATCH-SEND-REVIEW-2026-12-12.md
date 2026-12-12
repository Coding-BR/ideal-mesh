# A00 P117 — envio em lote do worker de criptografia FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** revisar o caminho Linux de envio `sendmsg`/UDP_GSO e `sendmmsg` do worker de criptografia, priorizado pelo inventário P109.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; `src/node/encrypt_worker.rs`, perfil Linux x86_64. Leitura estática do agrupamento, buffers FFI, limites, retorno dos syscalls, contabilidade e testes-fonte; nenhuma fonte upstream foi alterada. Sem build, teste, Miri, sanitizer, sinal injetado ou envio em runtime.

**Riscos do método:** o endereço real de `cmsg_buf` não foi medido; a revisão identifica ausência de garantia de alinhamento no tipo, não desalinhamento observado em execução. EINTR e erros de envio não foram injetados. A recuperação de perdas pelas camadas superiores não foi rastreada neste recorte.

**Interfaces e impacto:** `iovec`, `msghdr`, `cmsghdr`, `sockaddr_storage`, UDP_SEGMENT, `sendmsg(2)`, `sendmmsg(2)`, FDs UDP não bloqueantes e contadores de envio. Sem mudança de arquitetura, protocolo ou contrato do Ideal Mesh.

**Aceite:** seguir validade, alinhamento e duração dos ponteiros FFI; conferir limites dos arrays e lotes; rastrear envios parciais e erros até a fila do worker; separar risco de UB de perda condicional de pacotes.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Agrupamento e lifetime | O flush agrupa por destino, FD, socket conectado e identidade dos stats. Os `iovec` apontam para os `Vec<u8>` guardados pelo grupo; `msghdr`, `mmsghdr`, `iovec` e `sockaddr_storage` permanecem vivos durante a chamada síncrona. Os FDs ficam retidos pelos handles do grupo. | Não foi encontrada referência pendurada ou divergência entre destino e socket neste caminho. |
| Limites | `send_batch_gso` usa no máximo 64 iovecs; a elegibilidade exige pelo menos dois pacotes, tamanhos iguais salvo o último menor e lote não maior que 64. `send_batch_raw` limita o vetor a 32 mensagens e um iovec por mensagem; `flush_batch_sync` retoma em `sent + n` quando `sendmmsg` aceita apenas parte. O storage de endereço é preenchido a partir de `SocketAddr`. | Os índices, contagens e durações revistos ficam dentro dos arrays. O retorno parcial de `sendmmsg` é tratado no loop. |
| Buffer ancillary de UDP_GSO | `send_batch_gso` declara `let mut cmsg_buf = [0u8; 64]`, passa `as_mut_ptr()` para `msg_control`, obtém o primeiro cabeçalho via `CMSG_FIRSTHDR` e grava `cmsg_level`, `cmsg_type`, `cmsg_len` e o `u16` em `CMSG_DATA`. O array de bytes não declara alinhamento para `libc::cmsghdr`; o código não verifica o endereço antes de dereferenciar o ponteiro retornado. | **Lacuna de alinhamento FFI:** o tipo garante alinhamento 1, não o alinhamento de `cmsghdr`. Se o endereço efetivo não cumprir `align_of::<cmsghdr>()`, a gravação através de `(*cmsg)` é comportamento indefinido em Rust. A leitura estática não prova que o endereço em uma execução específica esteja desalinhado; não houve medição nem reprodução. |
| EINTR e erro duro | `is_send_backpressure` reconhece `WouldBlock`, `ENOBUFS` e `ENOMEM`; EINTR segue o ramo de erro duro. Se UDP_GSO falhar assim, o flush marca o grupo inteiro como não enviado, abandona os grupos restantes e retorna erro. No `sendmmsg`, marca o restante do grupo e abandona grupos posteriores. O worker Linux registra o erro e continua aguardando novos jobs; não termina por esse retorno. | Um EINTR local pode descartar os datagramas ainda pendentes no flush, inclusive de outros destinos agrupados no mesmo worker. Outros erros duros têm o mesmo comportamento. Isso é perda/atraso condicional de pacotes, não uma parada permanente do worker; nenhum gatilho remoto foi demonstrado. |
| Testes-fonte | Existem casos de elegibilidade GSO, roundtrip GSO quando suportado pelo kernel, roundtrip `sendmmsg` e roteamento de grupos a destinos distintos. Os testes foram lidos, não executados. Não foi encontrado caso de desalinhamento ou injeção de EINTR/erro duro. | A cobertura fonte verifica caminho normal e limites de batch, mas não as duas condições de risco descritas. |

## Resultado e classificação

**Possível comportamento indefinido por alinhamento do cmsg.** O buffer de controle usado por UDP_GSO é `[u8; 64]`, sem alinhamento explícito para `cmsghdr`, e o ponteiro vindo de `CMSG_FIRSTHDR` é dereferenciado para escrita. A regra de ponteiros Rust exige alinhamento apropriado ao tipo acessado. A falha depende do endereço efetivo; a revisão não mediu esse endereço e não confirma uma ocorrência em runtime. Recomenda-se storage alinhado explicitamente a `cmsghdr` (por exemplo, união/estrutura com membro de alinhamento apropriado) antes de manter a ativação de GSO como caminho preferido.

**Descarte condicional do restante do lote em erro de envio.** EINTR não é repetido nem classificado como backpressure. O flush contabiliza como não enviado o grupo corrente pendente e os grupos seguintes, devolve erro e o worker segue para o próximo ciclo. `sendmmsg` parcial é retomado corretamente; o caso de erro reportado pelo syscall não é. A condição depende de interrupção ou erro local e pode atrasar tráfego dos destinos que coincidirem no lote. Não foi demonstrado acionamento remoto nem falha de autenticação.

Nos demais contratos revistos, os ponteiros permanecem válidos durante os syscalls, os limites dos vetores são aplicados e o roteamento por destino é preservado. Não foi confirmada outra discrepância de memória neste recorte.

## Limites e próximos passos

- Resultado restrito ao SHA e ao perfil Linux x86_64 indicados; caminhos macOS/BSD/Windows não foram avaliados aqui.
- Sem build, testes, Miri, sanitizer, medição de alinhamento, envio, injeção de EINTR ou análise da recuperação nas camadas superiores.
- Corrigir a garantia de alinhamento do storage ancillary e adicionar uma verificação/teste focado; considerar retry EINTR nos dois wrappers Linux e evitar que uma falha em um grupo suprima os demais destinos. Preservar contadores de não enviados.
- Matriz N/D, revisão humana, fallback e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [Worker de criptografia e wrappers UDP no SHA auditado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/encrypt_worker.rs#L1060-L1945)
- [Critério Rust para ponteiros alinhados](https://doc.rust-lang.org/reference/behavior-considered-undefined.html)
- [Linux man-pages: retorno parcial e erros de sendmmsg](https://man7.org/linux/man-pages/man2/sendmmsg.2.html)
- [Linux man-pages: sendmsg e EINTR](https://man7.org/linux/man-pages/man2/sendmsg.2.html)
- [P109 — inventário da superfície unsafe/FFI](A00-P109-FIPS-UNSAFE-FFI-SURFACE-INVENTORY-2026-12-12.md)
- [P111 — buffer ancillary no DNS](A00-P111-FIPS-DNS-PKTINFO-ALIGNMENT-REVIEW-2026-12-12.md)
- [P113 — ancillary data na recepção UDP](A00-P113-FIPS-LINUX-UDP-ANCILLARY-AND-TRUNCATION-REVIEW-2026-12-12.md)
