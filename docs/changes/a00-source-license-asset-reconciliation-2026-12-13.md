# Registro P223 — reconciliação de assets nos sources

- **Objetivo:** confrontar os assets legais dos sources exatos dos crates com arquivos que os READMEs, SPDX e headers de P222 apontam.
- **Escopo:** 17 crates; 15 source SHAs do `.cargo_vcs_info.json` e dois tags rust-bitcoin independentes, pois os archives bitcoin não trazem SHA VCS.
- **Achados:** 51/51 arquivos selecionados (Cargo.toml.orig, README e src/lib.rs quando presentes) coincidem byte a byte com os blobs upstream. Em 16 dos 17 sources há arquivo integral de licença na árvore, ausente do `.crate`; o source de `if-watch` também não apresenta arquivo convencional.
- **Arquivos:** relatório/CSV P223; atualização dos índices e fichas FIPS, Freenet e rust-libp2p.
- **Checagens:** SHA dos 17 archives confere com P219/P222; CSV tem 17 versões únicas; links locais válidos; `git diff --check` sem erros; clones temporários limpos. Nenhum build/teste executado.
- **Limites:** arquivo presente no source não prova que foi redistribuído; `.cargo_vcs_info` não é atestado assinado. Sem conclusão jurídica ou seleção; Gate A00 pendente.
