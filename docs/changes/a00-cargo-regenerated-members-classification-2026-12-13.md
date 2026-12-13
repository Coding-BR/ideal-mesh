# A00 P237 — classificação de membros regenerated-only

Data: 13/12/2026. Tipo: análise de empacotamento e documentação; sem release.

## Objetivo e escopo

Classificar os 14 caminhos `regenerated-only` observados no P235 sem sobrescrever seus CSVs nem mudar o status dos pins.

## Resultado

- Dez caminhos ocultos são omitidos por `cargo package --list` em cópias sem `.git`; seus commits os rastreiam e os manifests/ignores não os excluem. A hipótese de publicação sem VCS é compatível, não comprovada.
- Dois `Cargo.toml.orig` são arquivos copiados/gerados pelo Cargo.
- `bs58/foo` e `symlink/appveyor.yml` permanecem sem origem demonstrada.
- Os oito candidatos P235 continuam com divergência de membros; nenhum é declarado equivalente.

## Verificações e limites

Consulta estática aos commits e `cargo package --offline --no-verify --list` em três cópias sem Git. Nenhum build script, teste ou código de candidato foi executado. Nenhuma dependência, arquitetura, snapshot ou ADR foi alterado; **sem mudança de arquitetura** e Gate A00 permanece PENDENTE.

Relatório: [P237](../analysis/A00-P237-CARGO-REGENERATED-MEMBERS-CLASSIFICATION-2026-12-13.md).
