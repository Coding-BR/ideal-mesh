# A00 P454 — comparação dos índices com crates.io

Em 15/12/2026, entre 16:32 e 16:33 UTC, foram coletados por HTTPS 998 arquivos distintos do [índice público](https://doc.rust-lang.org/cargo/reference/registry-index.html) em `index.crates.io`, além de `config.json`. A coleta privada ocorreu separadamente da mídia P448/P449.

## Resultado

O comando `bundle index-compare` comparou os objetos JSON completos das versões selecionadas pelos locks, incluindo dependências, recursos e estado de retirada. A comparação ignora apenas diferenças de formatação JSON e ordem das chaves.

| Perfil | Arquivos | Versões | Diferenças de metadados | Checksums divergentes | Ausentes |
| --- | ---: | ---: | ---: | ---: | ---: |
| FIPS | 409 | 448 | 0 | 0 | 0 |
| Freenet | 737 | 858 | 0 | 0 | 0 |
| rust-libp2p | 563 | 623 | 0 | 0 | 0 |

As configurações coincidiram. Os hashes dos conjuntos de referência por perfil foram

| Perfil | SHA-256 |
| --- | --- |
| FIPS | `52e00fddc4bac65911cc12d54210b2341a6f9549edb0e856baa941f83a918574` |
| Freenet | `0db4583f0f5dd4922abf89b42594e83c447367d4df626ca6076ee4fcfa381e18` |
| rust-libp2p | `6330690b0a8087ed8afbd91c10503d6028a8dbb4ec84eb3d00b36a9bde3cc4dd` |

O hash agrega, em ordem, `config.json` e os nomes de pacotes selecionados em minúsculas ordenados. Cada entrada contém o nome UTF-8, um byte zero e os 32 bytes do SHA-256 do arquivo recebido. Os arquivos de referência e relatórios completos permanecem privados.

## Limites

A comparação demonstra correspondência com as respostas HTTPS recebidas durante a coleta. A confiança depende do transporte e do ambiente de coleta. Ela não autentica a autoria dos pacotes, não garante que o índice permaneça inalterado e não substitui revisão de segurança ou licença. A execução offline e o aceite P35 continuam pendentes.
