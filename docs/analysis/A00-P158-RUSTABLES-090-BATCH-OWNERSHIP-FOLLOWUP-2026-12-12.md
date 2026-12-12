# A00 P158 — revalidação do `Batch` em `rustables 0.9.0`

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** verificar se `rustables 0.9.0` corrigiu o invariante de lifetime/destruição de `Batch` apontado por P112/P148 e se o FIPS v0.5.3 pode resolver essa versão dentro de sua dependência declarada.

**Escopo:** tag `v0.9.0`, commit `80e5eb6f9193867820f68c134bdd49fadce492f4`, leitura estática de `rustables/src/batch.rs`, `rustables/src/nlmsg.rs` e `rustables/Cargo.toml`; comparação com o manifesto e o lockfile do FIPS v0.5.3 fixado em `f4a5b4a8e61e340e6be7551608109a5c399f8353`. Nenhum código foi executado.

**Limites:** não houve build, teste, Miri, sanitizer, syscall Netlink, validação experimental de aliasing ou contato com mantenedores. A conclusão é uma comparação estática com P148, não uma reprodução de UB.

## Evidências

| Fronteira | Evidência | Conclusão limitada |
|---|---|---|
| Referência guardada | Em 0.9.0, `Batch` ainda declara `buf: Box<Vec<u8>>` antes de `writer: NfNetlinkWriter<'static>`. `Batch::new` ainda converte por `unsafe` uma referência `&mut Vec<u8>` para `'static`; o comentário do código continua chamando esse lifetime de “cheat”. | A referência autorreferente e a ordem de campos examinadas em P148 permanecem no fonte desta tag. |
| Encerramento | `finalize(self)` ainda grava o marcador final pelo writer e retorna `*self.buf`; `writer` permanece como campo do `self` consumido até a destruição do restante. `send(self)` chama `finalize`. | O fonte 0.9.0 não mostra a separação explícita do writer antes de mover o buffer que P148 identificou como necessária para resolver a obrigação de soundness. A classificação de P148 segue aplicável ao padrão observado, sem alegação de UB em runtime. |
| Implementação do writer | `NfNetlinkWriter<'a>` contém `buf: &'a mut Vec<u8>` e seus métodos escrevem diretamente nesse vetor. | Confirma que o campo de `Batch` guarda uma referência mutável ao objeto `Vec` dentro da caixa; o código consultado não apresenta um redesenho baseado em empréstimos temporários. |
| API documentada | O comentário de `finalize` menciona `FinalizedBatch` e retorno `None`, mas a assinatura real é `pub fn finalize(mut self) -> Vec<u8>`. | Há inconsistência documental no fonte consultado; ela não altera a assinatura observada nem constitui, por si, correção de lifetime. |
| Compatibilidade do consumidor | O FIPS v0.5.3 declara `rustables = "0.8.7"` e seu `Cargo.lock` fixa `0.8.8`. A sintaxe sem operador explícito é o requisito caret padrão do Cargo, equivalente a `^0.8.7`, cujo intervalo permanece em `0.8.x`. | O FIPS v0.5.3 não pode resolver `0.9.0` sob o requisito atual. Mesmo se a tag contivesse uma correção, seria necessária mudança de dependência e lockfile, seguida de revisão própria. |

## Resultado

**P148 não está resolvido em `rustables 0.9.0`.** O código da tag repete a referência mutável com lifetime forjado, a ordem de campos e o caminho de `finalize` já qualificados em P148. A documentação de retorno contém texto incompatível com a assinatura, mas não indica mudança de ownership. Não foi observada execução, crash ou corrupção.

O FIPS v0.5.3 permanece em `rustables 0.8.8`; seu requisito `0.8.7` exclui a série `0.9.x`. Assim, a dependência efetiva auditada continua sob a pendência P148, e a versão 0.9.0 não pode ser tratada como correção ou atualização compatível.

Não há alteração de pontuação, matriz, arquitetura ou decisão de adoção. A ficha FIPS permanece parcial e o gate A00 continua PENDENTE.

## Fontes

- [`Batch` na tag `v0.9.0`](https://gitlab.com/rustwall/rustables/-/blob/80e5eb6f9193867820f68c134bdd49fadce492f4/rustables/src/batch.rs)
- [`NfNetlinkWriter` na tag `v0.9.0`](https://gitlab.com/rustwall/rustables/-/blob/80e5eb6f9193867820f68c134bdd49fadce492f4/rustables/src/nlmsg.rs)
- [Manifesto do crate `rustables 0.9.0`](https://gitlab.com/rustwall/rustables/-/blob/80e5eb6f9193867820f68c134bdd49fadce492f4/rustables/Cargo.toml)
- [Manifesto do FIPS v0.5.3](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/Cargo.toml#L82-L93)
- [Lockfile do FIPS v0.5.3, pacote `rustables 0.8.8`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/Cargo.lock#L2723-L2737)
- [Requisitos de versão padrão no Cargo Book](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html#default-requirements)
- [P112 — ciclo de vida do buffer no FIPS](A00-P112-FIPS-RUSTABLES-BATCH-LIFETIME-REVIEW-2026-12-12.md)
- [P148 — qualificação de soundness](A00-P148-FIPS-RUSTABLES-BATCH-DROP-SOUNDNESS-QUALIFICATION-2026-12-12.md)
