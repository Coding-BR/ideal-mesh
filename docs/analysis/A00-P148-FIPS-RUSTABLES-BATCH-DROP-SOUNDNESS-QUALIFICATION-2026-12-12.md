# A00 P148 — obrigação de soundness no descarte de `rustables::Batch`

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** qualificar P112 à luz das regras da linguagem Rust e verificar se um cliente que usa somente a API segura pode alcançar o descarte do buffer enquanto o writer ainda guarda a referência.

**Escopo:** `rustables 0.8.8`, checksum `9dcec6ec717f4e94e85d1a576e9ed696d933f4a89aff3d33d8363703ac97bc7d`, fonte associada ao commit upstream `81e36090615defa5832847dcc54c63c008bc5c2e`, conforme P112. Leitura estática de `batch.rs` e `nlmsg.rs`, confrontada com a Rust Reference. Nenhum build, teste, Miri, sanitizer, syscall, alteração upstream ou experimento foi feito.

**Riscos do método:** a Rust Reference registra que a liveness exata das referências não está totalmente especificada e não há modelo formal completo para unsafe Rust. A classificação limita-se ao contrato de soundness e às operações observáveis no fonte.

**Interfaces e impacto:** descarte seguro de `Batch`, `Batch::finalize` e writer Netlink. Sem mudança de protocolo ou arquitetura Ideal Mesh.

**Aceite:** confirmar que descarte/finalização são alcançáveis por chamada segura; aplicar a ordem documentada de drop e as regras de validade sem alegar reprodução dinâmica.

## Evidências

| Fronteira | Evidência | Conclusão limitada |
|---|---|---|
| Construção segura | `Batch::new` é pública e segura. Cria `Box<Vec<u8>>`, converte uma referência mutável ao `Vec` para `'static` por bloco `unsafe` e guarda o writer no mesmo `Batch`. O comentário do pacote chama o lifetime de “cheat”. | O cliente não precisa de `unsafe` para criar e manter o estado autorreferente. A obrigação de manter a referência válida é interna ao pacote. |
| Destruição normal | Os campos são declarados na ordem `buf`, `writer`; `Batch` não implementa `Drop`. A Rust Reference determina drop dos campos de struct em ordem de declaração. Assim, o `Box<Vec<u8>>` é destruído antes do campo que contém o writer e sua referência mutável. O cliente alcança o caminho com `drop(Batch::new())`. | A API pública expõe um caminho seguro que libera o dono antes de descartar o campo referenciador. A sequência deixa a referência dangling durante a destruição segundo a fonte. |
| Regras da linguagem | A Rust Reference define UB para valores inválidos, exige que referências não sejam dangling e que todos os campos de uma struct tenham valores válidos. Também determina que código `unsafe` seja sound para clientes que interagem somente por código seguro. | A ordem de drop conflita com invariantes documentados de referências. Isso constitui defeito estático de soundness fortemente indicado e exige revisão/correção upstream antes de adoção. |
| Finalização | `finalize(self)` usa o writer para escrever o marcador final e então move `*self.buf` ao retorno, com o campo writer ainda pertencendo ao `self` consumido. `send(self)` também chega a `finalize`. | Há outro caminho de encerramento que exige tratar explicitamente a vida do writer antes de mover ou liberar o armazenamento. A revisão não usa esse caminho como prova dinâmica separada. |
| Limite do modelo | A Rust Reference declara que a liveness exata não está especificada, embora referências guardadas em campos privados também estejam sujeitas às regras de aliasing. | A análise não afirma qual efeito concreto um compilador produzirá nem declara crash, corrupção observada ou exploração. Miri pode auxiliar depois da revisão, mas não substitui o contrato de soundness. |

## Resultado e classificação

**Defeito estático de soundness fortemente indicado em API segura; sem reprodução de UB em runtime.** Um consumidor pode criar e descartar `Batch` usando somente chamadas seguras. Na destruição normal, o dono boxed é liberado antes do writer que contém uma referência `&mut` com lifetime forjado; `finalize` também encerra o batch sem encerrar explicitamente o writer antes de mover o `Vec`. A Rust Reference trata referência dangling como valor inválido e exige que código `unsafe` preserve soundness para clientes seguros.

A especificação também reconhece que a liveness exata no modelo de aliasing ainda não está totalmente formalizada. A conclusão desta análise estática é um defeito de soundness que bloqueia adoção até revisão/correção upstream, sem afirmar falha concreta em execução. P57 continua sendo achado separado de alinhamento.

## Próximos passos e limites

- Solicitar ao mantenedor prova/correção do contrato de lifetime. O writer deve deixar de conter a referência antes de mover ou liberar o `Vec`; alternativas incluem empréstimos temporários a partir de ponteiro cru encapsulado ou outro desenho que não armazene referência autorreferente.
- Reavaliar a versão corrigida com leitura de fonte e revisão independente; considerar Miri e casos de descarte/finalização em laboratório.
- Nenhum build, teste, Miri, UBSan, fuzzing, socket Netlink ou alteração de firewall foi executado.
- Pontuação permanece N/D, revisão humana pendente e Gate A00 PENDENTE. Nenhuma arquitetura, ADR, dependência ou snapshot foi alterado.

## Fontes

- [P112 — análise inicial do buffer e alcance no FIPS](A00-P112-FIPS-RUSTABLES-BATCH-LIFETIME-REVIEW-2026-12-12.md)
- [Fonte fixada de `Batch`](https://gitlab.com/rustwall/rustables/-/blob/81e36090615defa5832847dcc54c63c008bc5c2e/rustables/src/batch.rs)
- [Fonte fixada de `NfNetlinkWriter`](https://gitlab.com/rustwall/rustables/-/blob/81e36090615defa5832847dcc54c63c008bc5c2e/rustables/src/nlmsg.rs)
- [Rust Reference — comportamento indefinido, aliasing e validade de referências](https://doc.rust-lang.org/reference/behavior-considered-undefined.html)
- [Rust Reference — ordem de destruição dos campos](https://doc.rust-lang.org/reference/destructors.html#operation)
