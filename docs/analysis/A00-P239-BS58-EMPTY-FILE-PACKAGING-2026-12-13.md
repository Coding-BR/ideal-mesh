# A00 P239 — reconstrução da ausência de `bs58/foo`

Data: 13/12/2026. Estado: o histórico e o Cargo 1.76 fornecem um mecanismo forte e compatível com a ausência de `foo`; o processo efetivamente usado pelo publicador não está disponível para confirmação. Gate A00 permanece PENDENTE.

## Objetivo e método

Investigar por que o archive `bs58@0.5.1` não contém o arquivo vazio `foo`, embora a tag do release e o `.cargo_vcs_info.json` apontem ao commit `7d3c9282d2595612e5474df93dd0e017db9b684f`, no qual o arquivo está rastreado. Foram consultados os metadados públicos do crates.io/GitHub e o código-fonte do Cargo 1.76 fixado no Rust 1.76.0. A revisão do Cargo foi estática; nenhum código de candidato ou build script foi executado.

## Cronologia e árvores

| Evidência | Data/hora UTC | Resultado |
| --- | --- | --- |
| Commit `7d3c928...` | 2024-03-19 12:39:42 | Atualiza para 0.5.1; sua árvore contém `foo`. |
| Tag anotada `0.5.1` | 2024-03-19 12:43:12 | Aponta para `7d3c928...`, ainda com `foo`. |
| Author date de `4bc0821...` | 2024-03-19 12:42:59 | O commit remove somente `foo`; esta data antecede o registro do release. |
| Release no crates.io | 2024-03-19 12:50:23.529199 | `.crate` oficial tem checksum `bf88ba1141d185c399bee5288d850d63b8369520c1eafc32a0430b5b6c287bf4` e não contém `foo`. |
| Committer date de `4bc0821...` | 2024-03-19 12:54:47 | A remoção foi gravada como commit depois do horário do release. |

O commit `4bc0821b6f7a090f7ada3778bd00cf0557fe9660` tem como pai `7d3c928...`, mensagem “Remove accidental file” e remove `foo` ([commit](https://github.com/Nullus157/bs58-rs/commit/4bc0821b6f7a090f7ada3778bd00cf0557fe9660), [timestamps da API](https://api.github.com/repos/Nullus157/bs58-rs/commits/4bc0821b6f7a090f7ada3778bd00cf0557fe9660)). A tag `0.5.1` aponta ao pai, conforme o [objeto da tag](https://api.github.com/repos/Nullus157/bs58-rs/git/tags/54fd9a73d03b0d62921b27d47e5a0288485cba58). O registry registra o checksum e horário em sua [API do release](https://crates.io/api/v1/crates/bs58/0.5.1).

## Mecanismo compatível no Cargo 1.76

O Cargo 1.76, versão fixada no Rust 1.76.0, constrói a lista de arquivos antes de validar o estado Git. Na [seleção da `PathSource`](https://github.com/rust-lang/cargo/blob/c84b367471a2db61d2c2c6aab605b14130b8a31b/src/cargo/sources/path.rs#L245-L320), um caminho rastreado ausente no working tree recebe status `WT_DELETED`, é inserido em `skip_paths` e não entra em `src_files`. Em seguida, o [checador de VCS](https://github.com/rust-lang/cargo/blob/c84b367471a2db61d2c2c6aab605b14130b8a31b/src/cargo/ops/cargo_package.rs#L585-L625) procura arquivos sujos intersectando os status Git com essa lista já filtrada. Se o único arquivo sujo for `foo`, ausente de `src_files`, essa interseção pode ficar vazia; o código então registra o `HEAD` como SHA do VCS. A [serialização e a chamada do checador](https://github.com/rust-lang/cargo/blob/c84b367471a2db61d2c2c6aab605b14130b8a31b/src/cargo/ops/cargo_package.rs#L60-L115) também mostram que o formato contemporâneo de `.cargo_vcs_info.json` tem apenas `sha1`, sem campo `dirty`.

Essa sequência reproduz conceitualmente o archive observado: um checkout ainda em `HEAD=7d3c928...`, com a remoção local de `foo` já feita antes do commit `4bc0821...`, poderia empacotar sem `foo` e ainda registrar `7d3c928...`. A data de autoria anterior ao release e a data de commit posterior são compatíveis com essa hipótese; não provam quando o arquivo foi removido da máquina do publicador. O `cargo package --no-verify --list` atual no checkout limpo continua incluindo `foo`, o que confirma que a exclusão não vem do manifest nem das regras normais de inclusão verificadas hoje.

## Conclusão e limites

- A melhor explicação disponível é que `foo` foi removido do working tree entre a tag e a gravação do commit corretivo; a seleção de arquivos e a verificação VCS do Cargo 1.76 podiam omitir essa remoção do metadata, preservando o SHA do `HEAD` anterior.
- A hipótese é forte porque combina o nome/escopo do commit corretivo, a ordem das datas e o mecanismo exato do Cargo contemporâneo. Não há log de `cargo publish`, log de CI ou snapshot do diretório do publicador para provar que essa foi a execução real.
- O CSV P235, o checksum do archive e a divergência bruta de membros permanecem inalterados. O mecanismo explica este membro; não demonstra equivalência total do candidato `bs58` nem fecha o Gate A00.
- Nenhum snapshot, ADR, requisito ou dependência foi alterado. **Sem mudança de arquitetura**; nenhum build, teste ou código do candidato foi executado.

## Evidência e reprodução

- Commit com `foo`: [7d3c928...](https://github.com/Nullus157/bs58-rs/commit/7d3c9282d2595612e5474df93dd0e017db9b684f). Commit corretivo e exclusão: [4bc0821...](https://github.com/Nullus157/bs58-rs/commit/4bc0821b6f7a090f7ada3778bd00cf0557fe9660).
- [Cargo `path.rs` no commit c84b367](https://github.com/rust-lang/cargo/blob/c84b367471a2db61d2c2c6aab605b14130b8a31b/src/cargo/sources/path.rs) e [Cargo `cargo_package.rs` no mesmo commit](https://github.com/rust-lang/cargo/blob/c84b367471a2db61d2c2c6aab605b14130b8a31b/src/cargo/ops/cargo_package.rs). Esse SHA é a revisão Cargo fixada como submódulo pelo tag Rust 1.76.0.
- [API crates.io para bs58 0.5.1](https://crates.io/api/v1/crates/bs58/0.5.1): horário e checksum; o archive foi listado via `tar -tf`, sem extrair ou executar seu conteúdo.
