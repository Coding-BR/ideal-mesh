# A00 P238 — cronologia de publicação dos archives Cargo

Data: 13/12/2026. Tipo: análise de proveniência e documentação; sem release.

## Objetivo e escopo

Confrontar os timestamps exatos de criação de `symlink@0.1.0` e `bs58@0.5.1` no crates.io com os commits upstream relacionados aos dois arquivos source-only restantes do P237.

## Resultado

- `symlink/appveyor.yml`: o commit que adiciona o arquivo foi criado 1 h 14 min 2 s depois do release. Sua ausência no archive é compatível com a publicação anterior; o commit anterior, sem AppVeyor, é plausível, mas não comprovado como checkout de publicação.
- `bs58/foo`: o commit que inclui o arquivo precede o release em 10 min 41 s. `cargo package --no-verify --list` no checkout pinado inclui `foo`, mas o archive verificado pelo checksum oficial não; o motivo da omissão na publicação não foi encontrado.
- Os CSVs e hashes P233/P235 permanecem intactos. Nenhum status de candidato foi convertido em equivalência.

## Verificações e limites

Consulta GET às APIs de crates.io e GitLab, leitura da árvore do commit GitHub, SHA/listagem dos `.crate` em cache local e `cargo package --no-verify --list` no checkout de `bs58`. A listagem offline falhou por falta de `base58` no cache; a listagem online terminou com sucesso e mostrou `foo`. Nenhum build script, código de candidato ou teste foi executado. Nenhum snapshot, ADR, requisito ou dependência foi alterado; **sem mudança de arquitetura** e Gate A00 segue PENDENTE.

Relatório: [P238](../analysis/A00-P238-CRATE-PUBLICATION-TIMELINE-2026-12-13.md).
