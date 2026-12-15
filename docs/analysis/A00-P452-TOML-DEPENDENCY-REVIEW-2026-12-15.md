# A00 P452 — revisão do parser TOML

Data: 15/12/2026. A ferramenta de governança usa `toml` 1.2.3 com `std`, `serde` e `parse`. A dependência permite ler o formato Cargo.lock sem implementar um parser TOML próprio.

## Superfície e manutenção

O [projeto toml-rs](https://github.com/toml-rs/toml) mantém o parser e os tipos associados. O [pacote 1.2.3](https://docs.rs/toml/1.2.3/toml/) declara MIT ou Apache-2.0 e Rust mínimo 1.85. O lock registra as versões e checksums.

| Pacote adicionado ao lock | Versão | Licença declarada |
| --- | --- | --- |
| toml | 1.2.3 | MIT ou Apache-2.0 |
| toml_parser | 1.1.7 | MIT ou Apache-2.0 |
| toml_datetime | 1.1.3 | MIT ou Apache-2.0 |
| serde_spanned | 1.1.3 | MIT ou Apache-2.0 |
| winnow | 1.0.5 | MIT |
| toml_writer | 1.2.0 | MIT ou Apache-2.0 |
| indexmap | 2.15.0 | MIT ou Apache-2.0 |
| hashbrown | 0.17.2 | MIT ou Apache-2.0 |
| equivalent | 1.0.3 | MIT ou Apache-2.0 |

O grafo ativo da ferramenta usa o parser e seus tipos. Writer e indexmap aparecem no lock como dependências opcionais. A leitura é limitada a 32 MiB e mantém o limite padrão de recursão do parser. Não há execução de conteúdo TOML.

A consulta ao [RustSec](https://github.com/RustSec/advisory-db/tree/e38d1f9528843c0beafa140dfd9f646e74728dec/crates) encontrou o aviso [RUSTSEC-2024-0402](https://rustsec.org/advisories/RUSTSEC-2024-0402.html) para versões antigas de hashbrown, corrigido a partir de 0.15.1. A versão fixada é 0.17.2. Os demais nomes novos não tinham diretório de aviso nesse instantâneo. Essa consulta tem alcance limitado e deve ser repetida nas revisões de dependências.

## Alternativas e limites

Um parser parcial próprio teria risco de interpretar incorretamente TOML válido. O parser 0.8.23 também foi considerado e traz uma cadeia baseada em `toml_edit` para esse uso. A versão escolhida fornece leitura tipada com recursos de escrita desativados.

A entrada deve ser uma referência confiável. Limites de tamanho reduzem a exposição a arquivos grandes. A validação de integridade dos arquivos e das assinaturas continua separada da autenticação do lock.
