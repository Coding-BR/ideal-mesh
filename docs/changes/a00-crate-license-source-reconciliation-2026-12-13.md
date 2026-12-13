# Registro P221 — reconciliação de licença dos archives Cargo

- **Objetivo:** detalhar os seis casos GPL/LGPL/WTFPL sem caminho legal convencional apontados em P220, relacionando cada `.crate` ao repositório, commit e subdiretório registrados em `.cargo_vcs_info.json`.
- **Achados:** os sources fixados de Rustables e Freenet contêm arquivos completos de licença omitidos nos archives; o source de `rustables` também possui header no código que aponta ao `LICENSE` ausente. Tun contém declaração de manifest e badge WTFPL, sem texto integral localizado. Pav contém frase README “LGPL version 3” e manifest `LGPL-3.0-or-later`, diferença para revisão humana.
- **Arquivos:** relatório e CSV P221; atualização dos índices `README.md`, `CHANGELOG.md`, `docs/analysis/A00-P25-CARGO-SBOM-SNAPSHOTS-2026-12-11.md`, `docs/audit/ETAPA-00.md`, `FICHA-FIPS.md` e `FICHA-FREENET.md`.
- **Checagens:** hashes dos seis archives conferem com valores P219; commits VCS completos consultados; `git diff --check`, links relativos e estrutura do CSV passaram. Os clones upstream ficaram limpos.
- **Limites:** metadata `.cargo_vcs_info.json` não autentica o publicador nem prova source de publicação. Sem conclusão jurídica, teste, build, benchmark, alteração de dependência ou seleção. Gate A00 continua pendente.
