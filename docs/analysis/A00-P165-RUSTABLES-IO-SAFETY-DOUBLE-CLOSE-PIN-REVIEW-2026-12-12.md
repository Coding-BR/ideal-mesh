# A00 P165 — regressão de IO Safety em `Batch::send` e pin FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** verificar se o abort de `IO Safety violation` reportado em `rustables 0.8.7` também aparece na versão `0.8.8` travada pelo FIPS v0.5.3 e se a correção upstream está presente no artefato resolvido.

**Escopo:** issue upstream #12, merge request !23 e pacote `rustables 0.8.8` do `Cargo.lock` do FIPS. Leitura estática da origem do `.crate`, confirmada pelo checksum do lockfile e pelo `.cargo_vcs_info.json`. Caminho FIPS consultado em `src/gateway/nat.rs`. Nenhum binário, teste, socket Netlink, syscall ou regra de firewall foi executado.

**Aceite:** separar a falha de IO Safety do achado de lifetime P148; conferir se a implementação pinada ainda fecha manualmente um FD cujo dono RAII permanece vivo; não inferir sucesso em runtime apenas pela presença da correção.

## Evidências

| Fronteira | Evidência | Conclusão limitada |
|---|---|---|
| Relato original | A issue #12 descreve `rustables 0.8.7`, Rust `1.96.0` e abort em `Batch::send`: `OwnedFd` é destruído depois que seu descritor já havia sido fechado. O stack trace termina em `OwnedFd::drop`/`Batch::send`. A issue está fechada. | Há um relato upstream específico de regressão de IO Safety em 0.8.7; não é evidência de que o caso foi reproduzido no FIPS. |
| Correção upstream | A MR !23, mesclada em 23/06/2026, remove `socket_close_wrapper`, que chamava `nix::unistd::close` no descritor emprestado, e deixa a propriedade do socket com o `OwnedFd`. | A alteração é diretamente direcionada ao duplo fechamento relatado. A análise não executou o pipeline nem reproduziu o caso. |
| Artefato FIPS | O `Cargo.lock` fixa `rustables 0.8.8` com SHA-256 `9dcec6ec717f4e94e85d1a576e9ed696d933f4a89aff3d33d8363703ac97bc7d`, igual ao `.crate` verificado localmente. O metadata VCS associa o pacote ao commit `81e36090615defa5832847dcc54c63c008bc5c2e`. | A leitura corresponde ao artefato exato resolvido pelo lockfile, não apenas à branch atual do upstream. |
| Código 0.8.8 | `Batch::send` mantém o socket retornado por `nix::sys::socket::socket`, usa `as_raw_fd()` para bind/send/receive e não chama `close`. A fonte 0.8.8 não contém `socket_close_wrapper` nem `nix::unistd::close`. `QueryError::CloseFailed` ainda existe, mas não há chamada que o construa no código-fonte consultado. | O mecanismo de duplo fechamento removido pela MR não está presente no pacote pinado. Isso é verificação estática; não prova comportamento de runtime em todos os alvos. |
| Alcance no FIPS | `NatManager::cleanup` cria um `Batch`, acrescenta a remoção da tabela e chama `Batch::send`; o rebuild normal extrai bytes com `finalize` e usa socket Netlink próprio. | A regressão antiga era pertinente ao caminho de cleanup, mas o pin contém a alteração estática que remove a causa descrita. |

## Resultado e classificação

**Regressão de duplo fechamento relatada para `0.8.7`; correção upstream presente estaticamente em `0.8.8`, versão pinada pelo FIPS.** Não há base nesta revisão para atribuir o abort relatado ao FIPS v0.5.3. Nenhum teste ou execução foi feito para confirmar ausência do abort em runtime.

Este resultado **não resolve P148**: o `Batch` de `0.8.8` ainda mantém o lifetime mutável `'static` forjado entre `buf` e `writer`, e a análise de descarte seguro continua aplicável. P148 permanece um bloqueio independente de adoção até revisão/correção de ownership.

## Limites e próximos passos

- A issue upstream e a MR foram consultadas como evidência pública; nenhuma mensagem foi enviada ao mantenedor.
- Nenhum build, teste, Miri, sanitizer, syscall Netlink ou experimento com firewall foi executado.
- Para adoção futura, validar o cleanup num laboratório Linux descartável e manter a revisão independente de P148 como requisito separado.
- Nenhuma nota, dependência, arquitetura ou snapshot muda; Gate A00 permanece PENDENTE.

## Fontes

- [Issue rustables #12 — IO Safety violation](https://gitlab.com/rustwall/rustables/-/issues/12)
- [MR rustables !23 — remove fechamento manual do socket](https://gitlab.com/rustwall/rustables/-/merge_requests/23)
- [Fonte `Batch` no commit VCS do pacote pinado](https://gitlab.com/rustwall/rustables/-/blob/81e36090615defa5832847dcc54c63c008bc5c2e/rustables/src/batch.rs)
- [P112 — caminho `Batch::send` no FIPS](A00-P112-FIPS-RUSTABLES-BATCH-LIFETIME-REVIEW-2026-12-12.md)
- [P148 — obrigação de soundness de descarte seguro](A00-P148-FIPS-RUSTABLES-BATCH-DROP-SOUNDNESS-QUALIFICATION-2026-12-12.md)
