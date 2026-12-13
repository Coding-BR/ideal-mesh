# A00 P220 — inventário de caminhos de licença e notices nos pacotes Cargo

Data: 13/12/2026.

## Objetivo e escopo

Verificar quais arquivos com nomes usuais de licença, copyright ou notice estão efetivamente listados nos 650 archives `.crate` únicos dos perfis nativos P217/P218 e nas listas de conteúdo Cargo dos pacotes locais. Cada archive de registry usado aqui foi verificado contra o checksum do lockfile em P219. As fontes upstream permaneceram nos commits fixados e limpas.

O inventário cobre 909 associações componente/perfil dos SBOMs e acrescenta as três raízes (`fips-mesh`, `freenet` e `libp2p`), totalizando 912 linhas no CSV. Os dez crates locais do workspace rust-libp2p também foram inspecionados pela lista Cargo.

## Método

Para os archives de registry, `tar -tf <archive.crate>` listou caminhos sem extrair ou executar conteúdo. Foram classificados como arquivos de licença os nomes `LICENSE`, `LICENCE`, `COPYING` e variantes, incluindo arquivos em diretórios `licenses/` ou `licences/`; a busca de notices abrangeu `NOTICE`, `COPYRIGHT`, `PATENTS`, `AUTHORS`, `ATTRIBUTION` e `THIRD-PARTY-NOTICES` e variantes.

Para raízes e crates do workspace rust-libp2p, `cargo package --list --no-verify --offline --locked --manifest-path ... --package <nome@versão>` listou o conteúdo sem criar tarball, compilar ou executar testes. A licença declarada veio do SBOM/manifest. O [CSV P220](sbom/A00-P220-CRATE-LICENSE-ASSET-PATHS-2026-12-13.csv) registra perfil, escopo, purl, declaração, caminhos encontrados, hash do archive quando aplicável e resultado. Seu SHA-256 normalizado LF é `efdb4dd68ff2f5b67bed32600ebaa1242f71337a626c547d9bebcecd594f4fc9`.

## Resultado

| Perfil | Archives do registry | Com caminho legal reconhecido | Sem caminho reconhecido |
|---|---:|---:|---:|
| FIPS `v0.5.3` | 302 | 289 | 13 |
| Freenet `v0.2.177` | 402 | 381 | 21 |
| rust-libp2p `v0.57.1`, Noise+QUIC | 195 | 188 | 7 |
| **Total por perfil** | **899** | **858** | **41** |

As 899 associações incluem 650 versões únicas. Os 41 casos sem caminho reconhecido são 41 identidades únicas `nome@versão`; todos continuam com uma declaração de licença Cargo no SBOM. Dez crates locais do workspace rust-libp2p não são archives de registry; suas listas de pacote também não mostraram caminho convencional de licença/notice.

### Declarações de interesse sem arquivo de licença/notice reconhecido no archive

| Perfil | Pacote | Declaração Cargo preservada no SBOM |
|---|---|---|
| FIPS | `rustables@0.8.8` | `GPL-3.0-or-later` |
| FIPS | `rustables-macros@0.1.3` | `GPL-3.0-or-later` |
| FIPS | `tun@0.8.14` | `WTFPL` |
| Freenet | `freenet-crypto@0.1.0` | `LGPL-3.0-only` |
| Freenet | `freenet-macros@0.3.2` | `LGPL-3.0-only` |
| Freenet | `pav_regression@0.7.0` | `LGPL-3.0-or-later` |

O inventário encontrou caminhos para `freenet-stdlib@0.12.2` (`LICENSE.md`), `option-ext@0.2.0` (`LICENSE.txt`) e os `webpki-roots` presentes nos perfis (`LICENSE`). A tabela acima registra uma lacuna de evidência do archive, não uma conclusão de incompatibilidade ou ausência de termos de licença.

### Conteúdo dos pacotes raiz

- FIPS `fips-mesh@0.5.3` declara MIT; a lista de pacote inclui `LICENSE` e `packaging/debian/copyright`.
- Freenet `freenet@0.2.177` aponta `license-file = "LICENSE.md"`; essa lista inclui `LICENSE.md`.
- rust-libp2p `libp2p@0.57.1` declara MIT e o checkout contém `LICENSE`, mas a lista do pacote `libp2p` não inclui um caminho convencional de licença/notice. A mesma ausência foi observada nas listas dos dez crates locais do perfil. Isso não apaga o arquivo da raiz do checkout, mas a lista do crate publicado não demonstra que ele acompanha o pacote.

## Limites e continuação

A classificação é por caminho/nome. Não abre nem compara o conteúdo dos arquivos encontrados, não detecta texto de licença embutido em README/código, nem valida headers, notices de terceiros, completude do pacote ou obrigações de redistribuição. Os arquivos sem caminho reconhecido precisam de inspeção do source/archive e revisão humana; os demais também não recebem aprovação automática. A licença do Ideal Mesh e o modo planejado de distribuição ainda não estão definidos.

Nenhum código, dependência ou arquitetura mudou. Não houve build, teste, benchmark ou execução dos candidatos; nenhuma nota ou seleção foi alterada. Gate A00 permanece PENDENTE.
