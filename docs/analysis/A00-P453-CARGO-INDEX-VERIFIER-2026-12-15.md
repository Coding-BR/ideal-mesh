# A00 P453 — verificador do índice Cargo

Data: 15/12/2026. O comando `bundle index-verify` confere os registros selecionados do cache sparse contra um `Cargo.lock` de referência e verifica a configuração esperada de crates.io.

## Resultado privado

| Perfil | Arquivos de índice | Versões selecionadas | Arquivos ausentes | Versões ausentes | Checksums divergentes | Configuração e lock |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| FIPS | 409 | 448 | 0 | 0 | 0 | Correspondem |
| Freenet | 737 | 858 | 0 | 0 | 0 | Correspondem |
| rust-libp2p | 563 | 623 | 0 | 0 | 0 | Correspondem |

Os locks foram extraídos dos commits fixados em P292 durante P440. Seus hashes constam na [evidência P452](A00-P452-CARGO-CACHE-VERIFIER-2026-12-15.md). Os relatórios completos permanecem privados.

## Formato e limites

O verificador reconhece a versão 3 do cache com schema 2, confere a estrutura dos pares de versão e JSON e compara nome, versão e checksum dos registros. O formato é descrito no [código do Cargo](https://doc.rust-lang.org/nightly/nightly-rustc/src/cargo/sources/registry/index/cache.rs.html). A organização dos nomes e os campos do índice constam no [Cargo Book](https://doc.rust-lang.org/cargo/reference/registry-index.html).

A comparação cobre os registros exigidos pelo lock. Versões e arquivos adicionais não são avaliados quanto à necessidade. O lock não autentica os metadados de dependências do índice. A integridade da árvore é verificada com o inventário fixado P451 e a origem dos metadados exige validação independente. A compatibilidade com as toolchains Linux e a resolução offline continuam pendentes. O relatório mantém `lab_acceptance` como `not_assessed`.
