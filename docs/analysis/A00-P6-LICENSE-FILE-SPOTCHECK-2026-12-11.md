# A00 P6 — checagem pontual de arquivos de licença

Data: 11/12/2026
Estado: amostra documental registrada; revisão completa por arquivo e gate A00 pendentes.

## Escopo e método

Conferi os metadados `license` nos manifests Cargo dos pacotes abaixo e procurei nomes convencionais (`LICENSE*`, `COPYING*`, `NOTICE*`, `COPYRIGHT*`) na fonte extraída das versões exatas baixadas pelo Cargo durante P4/P5. Não examinei headers de código, arquivos fora desses padrões, assets, avisos incorporados ou os arquivos de todos os pacotes.

| Crate e versão | Perfil Linux P5 | Declaração do manifest Cargo | Arquivo convencional encontrado na fonte extraída |
|---|---|---|---|
| `rustables 0.8.8` | FIPS | `GPL-3.0-or-later` | Não encontrado |
| `rustables-macros 0.1.3` | FIPS | `GPL-3.0-or-later` | Não encontrado |
| `tun 0.8.14` | FIPS | `WTFPL` | Não encontrado |
| `freenet-crypto 0.1.0` | Freenet | `LGPL-3.0-only` | Não encontrado |
| `freenet-macros 0.3.2` | Freenet | `LGPL-3.0-only` | Não encontrado |
| `freenet-stdlib 0.12.2` | Freenet | `LGPL-3.0-only` | `LICENSE.md` encontrado; o início do texto identifica GNU LGPL versão 3, datada de 29/06/2007 |
| `pav_regression 0.7.0` | Freenet | `LGPL-3.0-or-later` | Não encontrado |

As declarações observadas coincidem com o inventário P4. Para `freenet-stdlib`, o arquivo encontrado confirma o tipo e a versão principal da licença indicada no manifest. Para os outros seis, “não encontrado” descreve apenas os nomes e o diretório inspecionados: não significa que o pacote não tenha uma declaração de licença, não valida os termos por completo e não afirma que o crate possa ser distribuído sem obrigações. Os links apontam para a fonte da versão publicada no registry.

## Fontes dos pacotes

- [rustables 0.8.8 — Cargo.toml](https://docs.rs/crate/rustables/0.8.8/source/Cargo.toml)
- [rustables-macros 0.1.3 — Cargo.toml](https://docs.rs/crate/rustables-macros/0.1.3/source/Cargo.toml)
- [tun 0.8.14 — Cargo.toml](https://docs.rs/crate/tun/0.8.14/source/Cargo.toml)
- [freenet-crypto 0.1.0 — Cargo.toml](https://docs.rs/crate/freenet-crypto/0.1.0/source/Cargo.toml)
- [freenet-macros 0.3.2 — Cargo.toml](https://docs.rs/crate/freenet-macros/0.3.2/source/Cargo.toml)
- [freenet-stdlib 0.12.2 — Cargo.toml](https://docs.rs/crate/freenet-stdlib/0.12.2/source/Cargo.toml) · [LICENSE.md](https://docs.rs/crate/freenet-stdlib/0.12.2/source/LICENSE.md)
- [pav_regression 0.7.0 — Cargo.toml](https://docs.rs/crate/pav_regression/0.7.0/source/Cargo.toml)

## Limites e próximos passos

Esta amostra não substitui a verificação integral dos arquivos distribuídos, cabeçalhos, avisos, conteúdo incorporado, features, alvos e formato de entrega. A licença do próprio Ideal Mesh continua indefinida. A compatibilidade entre componentes, as obrigações de distribuição e qualquer decisão de adoção exigem escopo de produto e revisão humana; este documento não é parecer jurídico.

Nenhum código ou dependência foi importado/atualizado no Ideal Mesh. Nenhum build, teste ou executável upstream foi rodado. A matriz continua N/D, nenhum candidato foi aprovado e o gate A00 permanece pendente.
