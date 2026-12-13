# A00 P235 — diferenças residuais de membros nos archives Cargo

Data: 13/12/2026. Tipo: ferramenta e documentação de auditoria; sem release.

## Objetivo e escopo

Reavaliar os oito pins de registry ainda com diferenças de membros após P234. Preservar P233/P234 e escrever resultados separados P235.

## Interfaces e mudança

- `atlas cargo-sourcecompare` aceita `--report-id P233|P234|P235`; sem a opção, mantém P233 sem fetch e P234 com fetch de submódulos.
- O ID escolhido também nomeia o diretório temporário; os prefixos aceitos para limpeza ficam limitados a esses IDs e modos.
- README, CHANGELOG, Etapa 00 e relatórios anteriores apontam para P235. Nenhum snapshot, ADR, requisito ou dependência foi alterado.

## Critérios de aceite e resultado

- Os oito pins selecionados e SHA-256 dos archives P219/P231 conferidos antes da comparação: atingido.
- 430/430 arquivos com caminho comum coincidem byte a byte; zero divergência de bytes.
- Diferenças restantes quantificadas: 155 arquivos somente no `.crate` e 14 somente no archive recriado; zero candidatos declarados equivalentes.
- Arquivos CSV/JSON P235 têm nomes próprios e hashes registrados; P233/P234 não foram sobrescritos.
- Nenhum código ou teste de candidato executado; `cargo package --no-verify` foi usado.

## Verificações e limites

`cargo fmt --check` e `cargo check --locked -p mesh-architecture` passaram no container Rust 1.100.1. No host Windows, a compilação MSVC não pôde prosseguir porque `link.exe` está ausente. `cargo test` não foi executado.

P235 classifica os membros, mas não conclui a causa dos arquivos extras em `ring`/`tracing` nem a diferença total de membership. Três manifests, 13 falhas de empacotamento e três commits indisponíveis continuam pendentes. Mudança sem impacto arquitetural: **sem mudança de arquitetura**, nenhum snapshot ou seleção alterados; Gate A00 segue PENDENTE.

Relatório e hashes: [P235](../analysis/A00-P235-RESIDUAL-CARGO-ARCHIVE-MEMBERSHIP-2026-12-13.md).
