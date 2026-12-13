# A00 P237 — classificação dos membros regenerated-only do Cargo

Data: 13/12/2026. Estado: dez caminhos ocultos compatíveis com seleção sem VCS; dois manifests são arquivos gerados; dois arquivos source continuam sem causa demonstrada; Gate A00 permanece PENDENTE.

## Objetivo e método

Classificar os 14 registros `regenerated-only-source-file` do P235 por regra de empacotamento e evidência dos commits fixados. A lista e hashes originais permanecem no [CSV P235 por arquivo](sbom/A00-P235-CARGO-UPSTREAM-CONTENT-FILES-2026-12-13.csv).

O trabalho consultou os manifests, `.gitignore` e árvores Git dos commits exatos. Também executou somente `cargo package --offline --no-verify --list` em cópias temporárias sem `.git` de `bech32` 0.11.1/0.12.0 e `lru-slab`; isso lista os caminhos e não roda build scripts ou código do candidato.

## Classificação

| Registros P235 | Caminhos | Classificação e evidência |
| --- | --- | --- |
| 10 | `bech32@0.11.1`: `.github/workflows/fuzz.yml`, `.github/workflows/rust.yml`, `.gitignore`; `bech32@0.12.0`: `.cargo/mutants.toml`, dois workflows `cron-weekly-*`, `fuzz.yml`, `rust.yml`, `.gitignore`; `lru-slab@0.1.2`: `.gitignore` | Todos são caminhos ocultos rastreados nos commits. Os manifests não declaram `include`/`exclude`, e os `.gitignore` fixados não ignoram esses caminhos. A listagem Cargo em cópias sem `.git` não incluiu nenhum deles. Os três `.crate` não registram `.cargo_vcs_info.json`, compatível com source sem diretório Git. A regra explica como esses caminhos poderiam ser excluídos, mas não prova o ambiente da publicação histórica. |
| 2 | `symlink@0.1.0`: `Cargo.toml.orig` em cada um dos dois commits candidatos | São cópias do manifest original produzidas durante o empacotamento Cargo (`cargo package --list` as classifica como `copy` baseada em `Cargo.toml`). O archive histórico não contém esse arquivo. Isso é diferença de formato/versão de empacotamento, não dois arquivos source ausentes. |
| 1 | `symlink@0.1.0` no commit `06fb69dc5a091e85c53b57b8f9b56c88cdc346b8`: `appveyor.yml` | O arquivo é rastreado e visível no commit de 27/01/2017, mas não aparece no commit candidato `f9fef0c05d2594bcfa763810046a473403d1cb53` de 26/01/2017 nem no `.crate`. Sem tag ou pin VCS no archive, não se escolhe qual histórico representa a publicação. |
| 1 | `bs58@0.5.1`: `foo` | Arquivo vazio, rastreado como blob regular no commit `7d3c9282d2595612e5474df93dd0e017db9b684f`; `.gitignore` e manifest não o excluem. O `.crate` registra esse SHA de commit, mas omite `foo`. Continua sem explicação. |

O Cargo Book diz que, sem `include`/`exclude`, são incluídos os arquivos do diretório; fora de um checkout Git, arquivos ocultos são pulados; dentro de Git, aplicam-se regras de ignore. Também mostra `Cargo.toml.orig` como arquivo de tipo `copy`, derivado do `Cargo.toml`. [Regras de `include`/`exclude`](https://doc.rust-lang.org/cargo/reference/manifest.html#the-exclude-and-include-fields), [arquivo `Cargo.toml.orig` gerado/copiado](https://doc.rust-lang.org/cargo/commands/cargo-package.html#options).

## Limites

- A ausência de `.cargo_vcs_info.json` em `bech32`/`lru-slab` não prova que a publicação usou source sem `.git`; apenas combina com a hipótese testada.
- Para `bs58`, o SHA VCS é um snapshot best-effort. Cargo alerta que essa metadata não verifica a proveniência nem garante que o conteúdo do tarball corresponda ao commit ([Cargo Book](https://doc.rust-lang.org/cargo/commands/cargo-package.html#cargo_vcs_infojson-format)).
- `foo` e `appveyor.yml` ainda precisam de evidência do source exato utilizado na publicação para sair de “não explicado”. Os status dos oito candidatos P235 permanecem divergentes por membership; P237 não os promoveu a equivalentes.
- Três diferenças de metadata em manifests, 13 falhas de empacotamento e três SHAs indisponíveis continuam pendentes.

Nenhum snapshot/ADR, requisito ou dependência foi alterado. **Sem mudança de arquitetura**; Gate A00 segue PENDENTE.

## Evidência e reprodução

- O follow-up [P238](A00-P238-CRATE-PUBLICATION-TIMELINE-2026-12-13.md) mostra que `symlink@0.1.0` foi publicado antes do commit que adiciona `appveyor.yml`; para `bs58/foo`, a ordem temporal confirma que o arquivo existia antes da publicação, sem explicar sua omissão.
- O follow-up [P239](A00-P239-BS58-EMPTY-FILE-PACKAGING-2026-12-13.md) identifica um mecanismo do Cargo 1.76 compatível com a ausência de `foo` e o SHA VCS do commit anterior; continua faltando registro direto da publicação para confirmar essa reconstrução.

- [Comparação P235 por candidato](sbom/A00-P235-CARGO-UPSTREAM-CONTENT-COMPARISON-2026-12-13.csv)
- [Comparação P235 por arquivo](sbom/A00-P235-CARGO-UPSTREAM-CONTENT-FILES-2026-12-13.csv)
- Controle de seleção em cópias temporárias sem `.git`: `cargo package --offline --no-verify --list --manifest-path <cópia>/Cargo.toml` para `bech32` 0.11.1, `bech32` 0.12.0 e `lru-slab` 0.1.2; nenhum caminho oculto acima apareceu na lista.
- [Commit bech32 0.11.1](https://github.com/rust-bitcoin/rust-bech32/tree/9f9e4b198bdca79ff42c91952e94627c6c35e88f), [bech32 0.12.0](https://github.com/rust-bitcoin/rust-bech32/tree/50a11bf10734434598385b9c19f1d3856fa9ed4f), [bs58](https://github.com/Nullus157/bs58-rs/tree/7d3c9282d2595612e5474df93dd0e017db9b684f), [lru-slab](https://github.com/Ralith/lru-slab/tree/bc52d2102cb496fb9074731d3ab590e9b24bed1e) e [symlink — commit candidato com AppVeyor](https://gitlab.com/chris-morgan/symlink/-/tree/06fb69dc5a091e85c53b57b8f9b56c88cdc346b8).
