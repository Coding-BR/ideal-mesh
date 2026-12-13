# A00 P234 — reconciliação de submódulos nos archives Cargo

Data: 13/12/2026. Tipo: ferramenta documental de auditoria; sem release.

## Objetivo e escopo

Determinar se os arquivos presentes nos `.crate` publicados e ausentes nos archives recriados de sete pins P233 eram conteúdo de submódulos registrados nos commits principais. Adicionar uma opção de análise explícita para baixar os gitlinks fixados e comparar os pacotes novamente.

## Interfaces e mudança

- `atlas cargo-sourcecompare` agora aceita PURLs repetidos e `--fetch-submodules`.
- O fetch fica desativado por padrão. Quando ativado, o Git usa HTTPS, helper de credenciais vazio, hooks desativados e `--checkout` no SHA de cada gitlink; o comando confere `git submodule status --recursive`.
- O CSV por candidato registra o status e os SHAs dos submódulos carregados. P233 conserva o modo sem submódulos; P234 grava em artefatos separados.
- Atualizados os índices README, CHANGELOG e Etapa 00. O relatório P233 foi ligado ao follow-up P234.

## Critérios de aceite e resultado

- Sete PURLs selecionados e sete commits de pacote conferidos: atingido.
- Gitlinks carregados nos SHAs registrados pelo commit pai: 7/7 candidatos com status verificado.
- Archives regenerados comparados com os `.crate` após carregar os submódulos: 3.490/3.490 arquivos byte a byte, zero diferenças de membership ou conteúdo.
- 3.281 entradas de source exclusivas dos archives publicadas foram reproduzidas a partir dos gitlinks correspondentes.
- Nenhum código, build script ou teste de dependência foi executado; `cargo package --no-verify` foi usado.

## Verificações e limites

`cargo fmt --check` e `cargo check --locked -p mesh-architecture` passaram no container `rust:1.100.1-slim`. `cargo test` não foi executado.

O resultado explica sete grupos de arquivos, mas não autentica os publicadores nem resolve os outros arquivos extras/gerados, os três manifests com metadata diferente, 13 falhas de empacotamento ou três SHAs indisponíveis. Mudança sem impacto arquitetural: nenhum snapshot, requisito normativo, seleção ou dependência foi alterado; Gate A00 segue PENDENTE.

Relatório e hashes: [P234](../analysis/A00-P234-SUBMODULE-CARGO-ARCHIVE-RECONCILIATION-2026-12-13.md).
