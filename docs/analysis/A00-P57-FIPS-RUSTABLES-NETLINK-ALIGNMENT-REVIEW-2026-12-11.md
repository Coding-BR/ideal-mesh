# A00 P57 — Netlink e casts de bytes no `rustables` do FIPS

Data: 11/12/2026.

## Objetivo, escopo e aceite

Objetivo: seguir o uso de `rustables` no gateway Linux do FIPS até o buffer Netlink, os tipos UAPI gerados e as operações de socket; revisar as precondições dos blocos `unsafe` de serialização e parsing.

Escopo: FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; lockfile fixa `rustables 0.8.8`, checksum `9dcec6ec717f4e94e85d1a576e9ed696d933f4a89aff3d33d8363703ac97bc7d`. O pacote do registry corresponde ao commit upstream `81e36090615defa5832847dcc54c63c008bc5c2e`, caminho `rustables`. Leitura estática de `build.rs`, `include/wrapper.h`, `batch.rs`, `nlmsg.rs`, `parser.rs`, `parser_impls.rs`, `query.rs`, `rule_methods.rs` e dos call sites em `src/gateway/nat.rs`. Referências: [codificação do Netlink no FIPS](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L540-L558), [rebuild e envio](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L922-L928), [cleanup com `Batch::send`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L443-L449), [fonte fixada `nlmsg.rs`](https://gitlab.com/rustwall/rustables/-/blob/81e36090615defa5832847dcc54c63c008bc5c2e/rustables/src/nlmsg.rs), [fonte fixada `parser.rs`](https://gitlab.com/rustwall/rustables/-/blob/81e36090615defa5832847dcc54c63c008bc5c2e/rustables/src/parser.rs). Não foram executados build, testes, Miri, link ou runtime.

Aceite: rastrear chamadas alcançáveis pelo gateway, separar bindings de tipos UAPI de chamadas de socket e determinar quais condições os casts de bytes precisam satisfazer, sem presumir que uma ocorrência lexical `unsafe` seja explorável.

## Evidências

| Área | Evidência | Conclusão limitada |
|---|---|---|
| Pin e geração de bindings | `Cargo.lock` fixa `rustables 0.8.8`; o `.cargo_vcs_info.json` do pacote registra o commit `81e36090615defa5832847dcc54c63c008bc5c2e`. `build.rs` usa Bindgen sobre `include/wrapper.h`, que inclui `linux/netlink.h`, `linux/netfilter/nfnetlink.h` e `linux/netfilter/nf_tables.h`; desativa `layout_tests`. O código de `src` não contém bloco `extern "C"` explícito. | A camada `sys` é principalmente tipos e constantes UAPI gerados dos headers. O transporte de socket passa por `nix`/`libc`; isso não equivale a revisão de todo o FFI transitivo nem prova layout no artefato de cada alvo. |
| Caminho alcançado no FIPS | `NatManager::encode_batch` instancia `Batch`, adiciona objetos e finaliza o buffer; o rebuild encaminha esses bytes ao kernel. `cleanup` também chama `Batch::send`, que usa o socket Netlink do `rustables` e o parser de respostas. | Os casts usados ao codificar estão no caminho normal de rebuild do gateway; a rotina de parser do pacote entra pelo cleanup. O FIPS possui ainda chamadas `libc` próprias em `nat.rs`, já mapeadas em P55. |
| Alinhamento dos cabeçalhos escritos | `NfNetlinkWriter::add_data_zeroed` arredonda offsets a múltiplos de quatro; depois cria `&mut nlmsghdr` sobre `Vec<u8>` por cast de `as_mut_ptr()`. `write_header` também cria `&mut nfgenmsg` do slice de bytes. O endereço inicial não recebe `align_to` nem verificação de alinhamento. | O padding garante somente o alinhamento relativo dos offsets. Os casts exigem que o endereço base satisfaça o alinhamento dos tipos UAPI. |
| Alinhamento do parser | `get_nlmsghdr`, `parse_nlmsg`, `read_attributes` e `NfNetlinkList::deserialize` leem `nlmsghdr`, `nfgenmsg`, `nlmsgerr` e `nlattr` por dereference de ponteiros obtidos de `&[u8]`; não usam `read_unaligned` nem verificam o endereço antes do dereference. [Requisito de alinhamento de raw pointers](https://doc.rust-lang.org/std/primitive.pointer.html) · [Comportamento indefinido por desalinhamento](https://doc.rust-lang.org/reference/behavior-considered-undefined.html) | Um dereference de ponteiro desalinhado é UB em Rust, inclusive em arquiteturas que toleram loads desalinhados. Os helpers consultados aceitam bytes e não estabelecem no tipo uma garantia de alinhamento. |
| Alocação no perfil FIPS | O writer usa `Vec<u8>` e o receptor do `query` também usa `Vec<u8>`. `Vec<T>` solicita layout compatível com `T`; para `u8`, o alinhamento requerido é 1. Não foi encontrada declaração `#[global_allocator]` no fonte FIPS; a revisão não mediu endereços nem executou o perfil. [Layout de `Vec`](https://doc.rust-lang.org/std/vec/struct.Vec.html) · [contrato de `GlobalAlloc`](https://doc.rust-lang.org/std/alloc/trait.GlobalAlloc.html) | Um alocador que retorne apenas o alinhamento solicitado pode produzir base incompatível com os cabeçalhos. Não foi demonstrado que o alocador padrão do binário FIPS entregue um endereço desalinhado; a exposição no perfil corrente permanece condicional e sem reprodução. |
| Limites de parsing | O parser valida tamanho mínimo/máximo do `nlmsghdr` e parte das estruturas externas. Nos caminhos de atributos, `nla_len` é usado para subtração e ranges de slices; índices Rust limitam acesso físico, mas um comprimento malformado pode causar panic. | Não foi encontrada corrupção de memória por esse caminho de indexação. A revisão não rastreou entrada remota até uma resposta Netlink nem demonstrou que mensagens de atributo desse tipo sejam processadas pelo cleanup FIPS. |

## Resultado e classificação

**Risco estático de soundness/alinhamento em código `unsafe` da dependência; nenhuma falha reproduzida no perfil FIPS.** O código alinha os offsets Netlink em quatro bytes, mas os blocos `unsafe` reinterpretam o início de buffers tipados como `Vec<u8>`/`&[u8]` como estruturas C sem validar a base. Rust exige alinhamento para dereference de ponteiro tipado. A segurança desses casts depende, portanto, de uma propriedade de alocação que o tipo `Vec<u8>` não expressa.

No uso FIPS revisado, `Batch` faz parte do rebuild de nftables e o cleanup chama o parser do pacote. O fonte não declara alocador global próprio, mas não foi feita execução para medir alinhamento. A conclusão é uma condição de UB possível com alocador válido que só assegure o alinhamento solicitado por `u8`; não há evidência de que isso ocorra no binário Linux padrão, nem de gatilho remoto, corrupção observada ou exploração.

## Relação com o Ideal Mesh e próximos passos

O ADR-0004 exige que a FFI necessária seja isolada e justificada; o ADR-0005 mantém qualquer seleção de núcleo pendente. Para fechar este ponto, o maintainer do `rustables` deve evitar referências tipadas sobre bytes sem garantia de alinhamento (por exemplo, cópia para valores alinhados ou leituras não alinhadas seguras) e documentar/testar as invariantes do buffer e do writer. Na avaliação do FIPS, preservar a distinção entre o caminho `Batch` seguro de alto nível, os casts internos e o socket `libc` próprio do gateway. Uma futura verificação dinâmica deve usar laboratório descartável e verificar Miri/UBSan em caso representativo, sem modificar regras reais do host.

## Limites e decisão

- Checkout FIPS permaneceu limpo e fixado no commit declarado; nenhuma alteração upstream foi feita.
- Revisão estática do pacote de registry fixado; sem build, testes, Miri, UBSan, fuzzing, alteração do firewall ou execução de socket.
- Não há CVSS, adoção ou decisão de rejeição. A condição de desalinhamento não foi reproduzida; revisão humana e Gate A00 continuam pendentes.
- Sem mudança de arquitetura: ADRs, snapshots e topologia mantidos.
