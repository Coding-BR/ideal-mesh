# A00 P25 — snapshots Cargo SBOM

Data: 11/12/2026

Escopo: documentação e três snapshots CycloneDX 1.6 para os commits fixados de FIPS, Freenet e rust-libp2p. Os grafos são perfis Linux x86-64 com dependências normal/build; Cargo metadata foi usado como catálogo e cargo tree package-scoped como fonte das arestas.

Pacotes/arestas: FIPS 304/700; Freenet 406/1.172; rust-libp2p 205/494. Coleta `--offline --locked`; sem build, teste ou benchmark de candidatos. Licenças são declarações de manifest, não parecer jurídico.

O relatório detalha lockfile hashes, limites e reprodução: [A00-P25](../analysis/A00-P25-CARGO-SBOM-SNAPSHOTS-2026-12-11.md). O conversor não foi versionado e o schema não recebeu validação independente; o gate A00 continua pendente. Matriz, requisitos e arquitetura não mudaram.
