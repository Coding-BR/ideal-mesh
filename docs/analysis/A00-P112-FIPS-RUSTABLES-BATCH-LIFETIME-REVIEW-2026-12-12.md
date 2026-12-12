# A00 P112 — ciclo de vida do buffer `Batch` em `rustables` no FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** confirmar como o `Batch` de `rustables` mantém e encerra a referência mutável ao buffer Netlink, e em quais caminhos FIPS alcança o envio/parser do pacote.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`, `rustables 0.8.8` e checksum do `Cargo.lock` `9dcec6ec717f4e94e85d1a576e9ed696d933f4a89aff3d33d8363703ac97bc7d`; fonte do pacote associada ao commit `81e36090615defa5832847dcc54c63c008bc5c2e`. Leitura estática de `batch.rs`, `nlmsg.rs`, `query.rs`, `parser.rs` e dos caminhos em `src/gateway/nat.rs`. Sem build, testes, Miri, sanitizer, syscall ou alteração upstream.

**Riscos do método:** não foi avaliado experimentalmente o modelo de aliasing/liveness dessa referência em Rust, nem a resposta do kernel. Não houve teste de injeção local em Netlink nem inspeção de deployment.

**Interfaces e impacto:** `Batch::new/add/finalize/send`, writer Netlink, socket Netfilter e encerramento do driver NAT. Sem mudança de protocolo Ideal Mesh.

**Aceite:** rastrear quem possui o `Vec<u8>` e quem o referencia até a destruição/movimentação; distinguir serialização de envio/parser; mapear o uso real pelo gateway FIPS; manter qualquer condição não reproduzida como pendente.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Pin do pacote | O lockfile fixa `rustables 0.8.8` e o checksum acima. O metadata VCS do pacote associa a fonte ao commit declarado. | As conclusões são sobre o pacote resolvido no lockfile, não sobre outras versões. |
| Referência armazenada | `Batch` declara `buf: Box<Vec<u8>>` antes de `writer: NfNetlinkWriter<'static>`. `Batch::new` cria a caixa e converte um `&mut Vec<u8>` para uma referência com lifetime `'static`; o comentário diz que o buffer fica retido enquanto o writer existir. O writer contém e usa essa referência para alterar o `Vec`. | A segurança depende de um invariante de lifetime/aliasing mantido manualmente, não expresso pelo tipo. O objeto é privado, mas a API pública permite criar e destruir um `Batch` com operações seguras. |
| Encerramento | `Batch` não declara `Drop`. Os campos de struct são destruídos em ordem de declaração. Assim, o dono `buf` é destruído antes do campo que contém a referência. No caminho `finalize(self)`, o writer acrescenta o marcador final e depois o método move `*self.buf` para o retorno, enquanto o campo `writer` ainda pertence ao `self` consumido. | A fonte não encerra explicitamente o writer antes de liberar ou mover o objeto referenciado. Isso deixa uma obrigação de soundness a confirmar: a referência mutável precisa estar fora de uso e deixar de ser live antes da liberação/movimentação do buffer. A leitura estática não fecha o modelo de aliasing nem demonstra UB em runtime. |
| Alcance no FIPS | `NatManager::cleanup` cria um `Batch`, acrescenta uma operação de remoção da tabela e chama `Batch::send`. O `NatDriver` alcança esse cleanup ao receber `Stop`, inclusive depois de processar um lote de comandos. | O caminho de envio/parser de `rustables` existe no encerramento do gateway e envia uma remoção de tabela, não um batch de regras individuais. Não foi demonstrado que bytes de peers mesh alimentem diretamente esse parser. |
| Rebuild normal | O rebuild do FIPS constrói um `Batch`, extrai seus bytes via `finalize` e os envia pelo caminho Netlink próprio de `src/gateway/nat.rs`, já revisto em P110. | A serialização do `Batch` participa de rebuild normal; `Batch::send` e o parser `recv_and_process` ficam no cleanup. Isso separa o caminho de serialização do caminho de ACK/parser. |
| Parser e alinhamento anterior | `Batch::send` chama `recv_and_process`, que recebe em `Vec<u8>` e chama `parse_nlmsg`; P57 já documenta casts desses bytes para estruturas UAPI sem garantia de alinhamento expressa. | P112 não reclassifica nem confirma o achado de alinhamento P57. Em ambos, o perfil efetivo e a ocorrência de desalinhamento não foram medidos. |

## Resultado e classificação

**Defeito estático de soundness fortemente indicado na superfície segura; sem UB observada em runtime ou exploração confirmada.** A qualificação P148 cruza a ordem de destruição e o caminho público de descarte com as regras de validade de referências da Rust Reference. A superfície segura permite que o `Box<Vec<u8>>` seja liberado antes do campo que guarda a referência, enquanto `finalize` também move o `Vec` com o writer ainda no `self` consumido. Isso exige revisão/correção antes de adoção. A especificação ressalva que a liveness exata de referências em código `unsafe` não tem modelo formal completo; portanto não se afirma reprodução, crash ou exploração observados.

Uma revisão do mantenedor deve estabelecer o invariante com clareza e, se necessário, encerrar o writer antes de mover/liberar o buffer ou substituir a referência persistente por ponteiro cru encapsulado com empréstimos temporários. Miri seria uma verificação complementar, não evidência já obtida. O risco P57 de casts desalinhados continua separado.

## Limites e próximos passos

- Fonte do pacote e call sites FIPS foram lidos estaticamente nos pins registrados; nenhum script ou código upstream foi executado.
- Sem build, testes, Miri, UBSan, fuzzing, Netlink real, alteração do firewall ou observação do deployment.
- O input do parser neste caminho vem do socket Netlink de cleanup; não foi feito threat model completo de processos locais capazes de enviar ao socket.
- Revisão humana do contrato de lifetime/aliasing; validação dinâmica isolada depois da revisão da superfície; manter P57 condicional e distinto.
- Matriz N/D, revisão humana e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; snapshots e ADRs mantidos.

## Fontes fixadas

- [Caminho FIPS de cleanup e `Batch::send`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L440-L450)
- [Worker NAT chama cleanup ao parar](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L1275-L1312)
- [`Batch` no pacote `rustables` fixado](https://gitlab.com/rustwall/rustables/-/blob/81e36090615defa5832847dcc54c63c008bc5c2e/rustables/src/batch.rs)
- [Writer e serialização no pacote `rustables` fixado](https://gitlab.com/rustwall/rustables/-/blob/81e36090615defa5832847dcc54c63c008bc5c2e/rustables/src/nlmsg.rs)
- [Parsing de respostas no pacote `rustables` fixado](https://gitlab.com/rustwall/rustables/-/blob/81e36090615defa5832847dcc54c63c008bc5c2e/rustables/src/query.rs)
- [Rust Reference: campos de struct são destruídos na ordem de declaração](https://doc.rust-lang.org/reference/destructors.html#operation)
- [Rust Reference: referência não pode ficar dangling](https://doc.rust-lang.org/reference/behavior-considered-undefined.html#dangling-pointers)
- [P148 — qualificação da obrigação de soundness na API segura](A00-P148-FIPS-RUSTABLES-BATCH-DROP-SOUNDNESS-QUALIFICATION-2026-12-12.md)
- [P57 — casts/alinhamento Netlink já registrados](A00-P57-FIPS-RUSTABLES-NETLINK-ALIGNMENT-REVIEW-2026-12-11.md)
