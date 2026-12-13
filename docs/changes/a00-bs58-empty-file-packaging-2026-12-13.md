# A00 P239 — reconstrução da ausência de `bs58/foo`

Data: 13/12/2026. Tipo: análise estática de empacotamento e documentação; sem release.

## Objetivo e escopo

Correlacionar a tag, o archive `bs58@0.5.1`, o commit corretivo que remove `foo` e o algoritmo do Cargo 1.76 usado no período.

## Resultado

- A tag 0.5.1 e o SHA VCS apontam a `7d3c928...`, com `foo`; o `.crate` oficial não contém esse arquivo.
- O commit “Remove accidental file” tem pai `7d3c928...`, author date anterior à criação do release e committer date posterior.
- No Cargo 1.76, uma remoção no working tree podia tirar o caminho de `src_files`; a checagem posterior de sujeira cruza status Git com essa lista já filtrada e pode não detectar a remoção, ainda registrando o SHA do HEAD. Isso explica fortemente o conjunto de observações, sem provar o comando ou estado real do publicador.
- Os dados P235 não foram reescritos nem promovidos a equivalência.

## Verificações e limites

Inspeção estática do código Cargo no commit fixado pelo Rust 1.76.0, metadados da tag e commits GitHub, API do crates.io e SHA/listagem do `.crate`. Não executei Cargo 1.76 nem código de candidato; a listagem anterior com Cargo atual inclui `foo`. Nenhum snapshot, ADR, requisito ou dependência foi alterado; **sem mudança de arquitetura** e Gate A00 permanece PENDENTE.

Relatório: [P239](../analysis/A00-P239-BS58-EMPTY-FILE-PACKAGING-2026-12-13.md).
