# A00 P233 — comparação dos archives Cargo com o source upstream

Data: 13/12/2026. Estado: 651 pins registry processados; Gate A00 permanece PENDENTE.

## Objetivo e método

P233 compara os arquivos de cada `.crate` já verificado em P219 com um archive recriado do commit upstream indicado por P225/P231. Antes da comparação, o comando recalcula os 650 SHA-256 dos archives e exige que coincidam com P219 e P231. O pin adicional de `symlink@0.1.0` é mantido como segundo candidato, por isso há 651 registros.

Para cada commit, o comando faz fetch raso em um checkout Git temporário e roda `cargo package --no-verify`. Essa opção não executa a etapa de build/verificação do pacote. O comando não roda testes nem código das dependências. Os membros tar são validados antes da extração contra traversal, links, tipos especiais, caminhos incompatíveis com Windows, duplicatas e expansão acima de 512 MiB.

Os arquivos são comparados por caminho relativo. `Cargo.toml`, `Cargo.lock` e `.cargo_vcs_info.json` são classificados como gerados pelo Cargo; `Cargo.toml.orig` e os demais arquivos do pacote são comparados. Um arquivo conta como match normalizado apenas quando a única diferença é CRLF versus LF. A ferramenta não inicializa submódulos Git.

## Resultados

- 651 candidatos em 332 repositórios; 635 archives puderam ser recriados e comparados.
- 607 candidatos tiveram todos os arquivos de source comparáveis iguais byte a byte; outros dez ficaram iguais após normalizar CRLF/LF.
- 18 candidatos apresentaram diferença de conteúdo ou de membros. No total, foram 3.436 membros presentes apenas no archive publicado, 14 presentes apenas no archive recriado e três diferenças de bytes em arquivos com o mesmo caminho.
- As três diferenças de bytes são `Cargo.toml.orig` de `form_urlencoded@1.2.2`, `idna@1.1.0` e `percent-encoding@2.3.2`. Nos archives publicados, `categories` muda de `no_std` para `no-std` em `form_urlencoded` e `percent-encoding`; em `idna`, `keywords` muda de `no_std` para `no-std`. Os manifests nos commits pinados mantêm `no_std` ([form_urlencoded](https://github.com/servo/rust-url/blob/91377f48bf35011d042aa5abef9e7f2a0a625aaa/form_urlencoded/Cargo.toml), [idna](https://github.com/servo/rust-url/blob/91377f48bf35011d042aa5abef9e7f2a0a625aaa/idna/Cargo.toml), [percent-encoding](https://github.com/servo/rust-url/blob/91377f48bf35011d042aa5abef9e7f2a0a625aaa/percent_encoding/Cargo.toml)). Os três archives registram `archive_vcs_dirty=true`; os outros arquivos de source desses pacotes coincidem. O follow-up [P240](A00-P240-CARGO-PUBLISH-NO-STD-MANIFESTS-2026-12-13.md) correlaciona as alterações aos quatro manifests corrigidos no PR upstream #1064, aberto depois da publicação; evidência forte de ajuste pré-publicação, sem log do publicador.
- No P233, parte das diferenças de membros envolvia árvores vendorizadas (`aws-lc`, `xz`, `bluer`, `dbus`, OpenTelemetry, `jemalloc` e `zstd`), que o primeiro comando não baixava. O follow-up [P234](A00-P234-SUBMODULE-CARGO-ARCHIVE-RECONCILIATION-2026-12-13.md) carregou os gitlinks fixados e reproduziu byte a byte os sete archives. O [P235](A00-P235-RESIDUAL-CARGO-ARCHIVE-MEMBERSHIP-2026-12-13.md) reavaliou os oito pins restantes: 430 caminhos comuns coincidem, mas persistem 155 membros archive-only e 14 source-only; `ring` e `tracing` ainda não foram reconciliados integralmente.
- 13 registros receberam status `cargo-package-failed`: oito porque o processo Cargo terminou com erro (dois por `Cargo.lock` modificado durante a preparação, três por dependências `path` sem versão em membros default do workspace e três por dependências yanked na resolução) e cinco porque, após o Cargo sair com sucesso, o caminho de `.crate` esperado não foi encontrado. A mensagem dos cinco últimos não prova que Cargo não criou outro artifact nem que falhou no empacotamento. P243 encontra diferenças estáticas de versão (`http`, `reqwest`), de nome (`directories-next`) e de caminho de workspace (`rand_chacha`, `dirs-sys-next`); esses cinco continuam sem comparação completa. P244 verifica que os três erros de dependência `path` vieram de membros default selecionados porque a chamada P233 não passou `--package`; também continuam sem comparação corrigida. P245 relaciona os dois erros de lock às versões dos manifests e contextualiza os três erros de resolver com archives que travam dependências atualmente yanked. Nos registros de `cargo-package-failed`, o campo `archive_vcs_dirty` não foi lido antes da saída e não deve ser interpretado como metadata ausente. [P243](A00-P243-CARGO-PACKAGE-EXPECTED-ARTIFACT-TRIAGE-2026-12-13.md) · [P244](A00-P244-CARGO-PACKAGE-WORKSPACE-DEFAULT-MEMBERS-2026-12-13.md) · [P245](A00-P245-CARGO-LOCK-AND-YANKED-RESOLUTION-TRIAGE-2026-12-13.md).
- Na rodada P232, os pins de `spin@0.9.9`, `rand_core@0.9.5` e `directories@6.0.0` não foram recuperados nos remotes consultados. P246 recuperou o SHA de `spin` no Codeberg e P247 comparou 20/20 membros source do archive; P248 recuperou `rand_core` no repositório próprio e comparou 11/11 membros source. Não houve diferença de bytes ou caminhos source nesses dois archives. O pin de `directories` permanece sem recuperação após consulta a 39 forks GitHub e uma fork Codeberg. O diagnóstico original do processo P233 e os CSVs não foram alterados. [P246](A00-P246-UPSTREAM-PIN-ALTERNATE-REMOTE-TRIAGE-2026-12-13.md) · [P247](A00-P247-SPIN-0.9.9-ARCHIVE-SOURCE-CONTENT-COMPARISON-2026-12-13.md) · [P248](A00-P248-RAND-CORE-0.9.5-ARCHIVE-SOURCE-CONTENT-COMPARISON-2026-12-13.md).
- Nos 635 archives recriados, o metadata VCS gerado pelo Cargo coincidiu com o commit e o caminho esperados em 635/635.

## Artefatos

- [CSV por candidato](sbom/A00-P233-CARGO-UPSTREAM-CONTENT-COMPARISON-2026-12-13.csv) — status agregado, hashes dos archives e diagnósticos.
- [CSV por arquivo](sbom/A00-P233-CARGO-UPSTREAM-CONTENT-FILES-2026-12-13.csv) — caminho, comparação e SHA-256 de cada membro.
- [Resumo JSON](sbom/A00-P233-CARGO-UPSTREAM-CONTENT-SUMMARY-2026-12-13.json) — hashes dos insumos e saídas, contagens, método e limites.
- [Implementação Rust](../../tools/mesh-architecture/src/dependency_atlas/source_compare.rs) e [despacho da CLI](../../tools/mesh-architecture/src/main.rs).

Hashes SHA-256 das saídas desta execução:

| Arquivo | SHA-256 |
| --- | --- |
| CSV por candidato | `42530fec13fc7a4bc3b2df49d07887b9ac6770f6678614aa87357b5863445bc8` |
| CSV por arquivo | `b696557a1caf19f9ed4d26fe1ddcb937b15656a190567554f66de32bbe55e112` |
| Resumo JSON | `4341d45fd009ec937a10cb6aba17b63ec3fdd0812734f39162822e56583aae85` |

## Reprodução

Da raiz do repositório, com o cache Cargo contendo os 650 `.crate` examinados:

```text
cargo run --locked --manifest-path tools/mesh-architecture/Cargo.toml -- atlas cargo-sourcecompare docs/analysis/sbom 2026-12-13 CARGO_ARCHIVE_DIR \
  docs/analysis/sbom/A00-P219-REGISTRY-ARCHIVE-CHECKSUMS-2026-12-13.csv \
  docs/analysis/sbom/A00-P225-UPSTREAM-DEPENDENCY-NODES-2026-12-13.csv \
  docs/analysis/sbom/A00-P231-CARGO-ARCHIVE-SOURCE-PINS-2026-12-13.csv
```

## Verificações e limites

- `cargo fmt --manifest-path tools/mesh-architecture/Cargo.toml -- --check` — passou.
- `cargo check --locked -p mesh-architecture` em `rust:1.100.1-slim` — passou.
- A execução completa do `atlas cargo-sourcecompare` terminou com 651 resultados e os hashes acima.
- `cargo test` não foi executado.

Um match vincula os arquivos não gerados do archive ao commit público selecionado, sob as regras de empacotamento da versão Cargo usada nesta execução. Ele não autentica quem publicou a crate, não prova conformidade legal e não resolve arquivos de submódulos ausentes no checkout. P240 explica fortemente a origem provável das três diferenças de manifest, mas não altera sua classificação byte a byte nem as declara como equivalentes. As diferenças de membros, as 13 falhas de empacotamento e os três SHAs indisponíveis continuam como itens de análise; nenhum foi tratado como match. Nenhuma dependência, seleção, arquitetura ou snapshot do projeto mudou.
