# A00 P244 — falhas de `cargo package` em membros default de workspaces

Data: 13/12/2026. Estado: três erros P233 foram atribuídos à seleção implícita de membros default dos workspaces, não a uma falha demonstrada do manifest de cada crate alvo. A reprodução com seleção explícita não foi executada. Gate A00 permanece PENDENTE.

## Objetivo, escopo e aceite

Reexaminar `redb@4.3.0`, `gimli@0.33.0` e `object@0.39.1`, cujos comandos P233 falharam ao validar dependências `path` sem versão em um manifest irmão do workspace. O escopo é relacionar o diagnóstico à seleção feita pelo comando P233, conferir os manifests default do workspace e os arquivos dos archives oficiais com hashes P219. O aceite é determinar se a falha avaliava somente o crate pretendido e preservar a distinção entre erro do comando e equivalência do archive.

Risco: tratar erro de um membro auxiliar escolhido implicitamente como defeito no crate do purl, ou classificar o archive oficial como reproduzido sem executar uma comparação com seleção correta. Nenhuma reprodução foi feita porque esta análise é estática; o estado P233 e seus CSVs ficam preservados.

## Método e comando observado

`source_compare.rs` invoca `cargo package --no-verify --quiet --manifest-path <manifest>` e não fornece `--package`. Para um manifest na raiz de workspace, o Cargo seleciona por padrão os membros listados em `workspace.default-members`; a documentação do [Cargo Book](https://doc.rust-lang.org/nightly/cargo/commands/cargo-package.html#package-selection) descreve essa regra e informa que `--package` limita a seleção. A mesma página explica que `cargo package` carrega e valida o workspace antes de gerar o archive e que dependências `path` de pacotes publicáveis precisam declarar uma versão.

Foram conferidos os erros P233, os manifests raiz e auxiliares nos commits pinados, os manifests original/normalizado dos três archives e seus membros tar. Os SHA-256 locais coincidem com P219. Nenhum Cargo, build, teste, script ou código de candidato foi executado nesta triagem.

## Evidências

| Crate | Workspace no commit P233 | Manifest que causou o erro | Evidência no archive oficial | Leitura |
| --- | --- | --- | --- | --- |
| `redb@4.3.0` | A raiz fixa `default-members` incluindo o pacote principal, `redb-derive`, `redb-derive-rename-test` e `redb-python`. | `crates/redb-python/Cargo.toml` define `publish = false`, mas declara `redb = { path = "../.." }` sem versão. O erro P233 aponta a esse manifest. | SHA-256 `fb338a6c67830a61bed824b78c2bb034ab1ff401a20616bd7957524f4fdc2f22`. O archive contém os manifests do pacote `redb`, mas não contém `crates/redb-python/Cargo.toml`. | A execução no manifest raiz pode selecionar `redb-python` como membro default e falhar antes de concluir a tarefa para `redb`. O diagnóstico não demonstra que o manifest do pacote `redb` seja inválido para publicação. |
| `gimli@0.33.0` | A raiz inclui `.` e `crates/examples` em `default-members`. | `crates/examples/Cargo.toml` declara `gimli = { path = "../..", default-features = false }` sem versão. O erro P233 aponta ao pacote `crates/examples`. | SHA-256 `0bf7f043f89559805f8c7cacc432749b2fa0d0a0a9ee46ce47164ed5ba7f126c`. O archive contém os manifests do crate `gimli`, mas não o manifest `crates/examples/Cargo.toml`. | A seleção default do workspace explica por que um exemplo local pode abortar o comando usado para avaliar o crate `gimli`. A equivalência do archive continua sem comparação completa. |
| `object@0.39.1` | A raiz inclui `.` e `crates/examples` em `default-members`. | `crates/examples/Cargo.toml` define `object-examples` e declara `object = { path = "../..", default-features = false }` sem versão. O erro P233 aponta a esse pacote. | SHA-256 `2e5a6c098c7a3b6547378093f5cc30bc54fd361ce711e05293a5cc589562739b`. O archive contém os manifests do crate `object`, mas não o manifest `crates/examples/Cargo.toml`. | A execução na raiz seleciona o pacote auxiliar junto com `object`; esse erro não prova falha de empacotamento do crate alvo. A equivalência do archive segue sem comparação completa. |

Fontes dos manifests fixados: [redb e `redb-python`](https://github.com/cberner/redb/tree/2de02fa48d1b8e265f388ea90151bf86f452e562), [gimli e `crates/examples`](https://github.com/gimli-rs/gimli/tree/033ef8dd5748236aa5bcecc868207a40e4e3f597/crates/examples), [object e `crates/examples`](https://github.com/gimli-rs/object/tree/e5ffee99b041b9fe12b9b203da587fccecdd72a1/crates/examples).

## Conclusão e continuidade

Nos três casos, P233 reporta corretamente que o comando invocado terminou com erro. Porém, como o comparador passou apenas o manifest raiz e omitiu `--package`, a seleção segue os `default-members` e inclui justamente os membros auxiliares citados nas mensagens. Os archives oficiais não incluem esses manifests auxiliares; suas listas de arquivos são controladas pelo empacotamento do crate alvo.

Isso identifica uma limitação de seleção no método P233. Não prova que os três archives sejam reproduzíveis do commit. Uma reprodução futura deve selecionar apenas `redb`, `gimli` ou `object` com `--package`/manifest alvo, capturar os artifacts e comparar seus membros antes de alterar o status. P244 não modifica CSVs ou hashes P233 e não promove equivalência.

Após P243 e P244, restam sem análise os outros cinco erros de processo P233: dois por `Cargo.lock` modificado e três por dependências yanked na resolução. Os cinco artifacts esperados ausentes continuam sob a ressalva P243; três pins de source permanecem indisponíveis em P232.

Sem mudança de dependência, seleção, snapshot ou arquitetura. Nenhum teste, build, script ou código de candidato foi executado. Gate A00 permanece PENDENTE.
