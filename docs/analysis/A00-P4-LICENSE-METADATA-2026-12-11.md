# A00 P4 — inventário preliminar de metadados de licença

Data: 11/12/2026
Estado: metadados Cargo inventariados; verificação de arquivos/licenças e gate A00 pendentes.

## Escopo e método

Nos commits fixados pela P0, consultei `cargo metadata --locked --all-features --format-version 1` em cada workspace e exportei um registro por pacote com projeto, release, SHA, escopo (workspace/registry/outra fonte), nome, versão, origem, expressão de licença e presença do campo `license-file`. O inventário está em [A00-P4-DEPENDENCY-LICENSES-2026-12-11.csv](A00-P4-DEPENDENCY-LICENSES-2026-12-11.csv).

| Projeto | Pacotes no metadata | Membros locais do workspace | Pares crate/versão crates.io no P1 |
|---|---:|---:|---:|
| FIPS v0.5.3 | 449 | 1 | 448 |
| Freenet core v0.2.176 | 877 | 19 | 858 |
| rust-libp2p v0.57.1 | 691 | 68 | 623 |
| **Total** | **2017** | **88** | **1929** |

O grafo foi pedido com todas as features Cargo, cobrindo também dependências opcionais, membros auxiliares, exemplos e testes do workspace. Estes números não são um SBOM final nem descrevem apenas o binário/runtime padrão; targets e features devem ser filtrados quando a composição de produção for definida. O [Cargo metadata](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html) fornece metadados de pacotes/dependências e ativa todas as features selecionadas quando recebe `--all-features`. O CSV registra os campos declarados nos manifests e não inclui caminhos absolutos da máquina.

## Achados preliminares

### FIPS

O pacote `fips-mesh 0.5.3` declara MIT; no grafo metadata de 449 pacotes, não encontrei pacote sem `license` nem `license-file`. O modo all-features traz, entre outras declarações, `GPL-3.0-or-later` nos pacotes `rustables` e `rustables-macros`, `WTFPL` em `terminfo` e `tun`, e `CDLA-Permissive-2.0` em versões de `webpki-roots`. A ativação e distribuição desses componentes precisam ser mapeadas por feature e alvo antes de avaliar compatibilidade. A leitura desta etapa não determina se cada pacote é incluído em uma distribuição específica. [Manifest do pacote](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/Cargo.toml) · [Licença do repositório](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/LICENSE)

### Freenet core

Dos 877 pacotes, 858 são pares crates.io já contados no P1 e 19 são membros locais. Nenhuma dependência externa ficou sem `license`/`license-file` no metadata. **Onze membros locais** não declaram nenhum dos dois campos: `freenet-ping-app`, `freenet-ping-contract`, `freenet-ping-types`, `netcheck`, `test-contract-delta-trap`, `test-contract-integration`, `test-contract-mock-aligned`, `test-contract-requires-related`, `test-contract-update-nochange`, `test-contract-update-validates` e `test-contract-update-validates-off`. Vários são contratos ou harnesses; a falta de metadado não prova, por si só, que o pacote do core tenha licença desconhecida, mas exige delimitar o que entra no uso/distribuição pretendido.

O pacote `freenet 0.2.176` referencia arquivo de licença em vez de expressão SPDX; a P0 registra a licença do core como AGPL-3. `freenet-stdlib` e `freenet-crypto` aparecem no all-features sob `LGPL-3.0-only`; `freenet-test-network` também declara essa licença. A presença no grafo all-features não resolve se esses componentes são usados pelo perfil escolhido. [Manifest do core](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/Cargo.toml) · [Licença do core](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/LICENSE.md)

### rust-libp2p

O metadata encontrou 691 pacotes (623 pares crates.io do P1 e 68 membros de workspace); todos declararam `license` ou `license-file`. O crate facade `libp2p 0.57.1` declara MIT. No conjunto aparecem, entre outras, `CDLA-Permissive-2.0` para pacotes de raízes WebPKI, `MPL-2.0` em `option-ext` e a alternativa `LGPL-2.1-or-later` na expressão de `r-efi`. A seleção efetiva de alternativas e os arquivos/notices ainda precisam ser verificados para o subconjunto usado. [Manifest da facade](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/libp2p/Cargo.toml) · [Licença do workspace](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/LICENSE)

## Limites e pendências

- O CSV reproduz as declarações de `cargo metadata`; não examina textos de licença, avisos de copyright, headers por arquivo, conteúdo embarcado, licenças de assets nem obrigações de distribuição.
- Expressões e arquivos indicados por dependências não foram validados contra SPDX nem interpretados juridicamente. Os componentes opcionais, testes e outros alvos ainda precisam ser separados do perfil real.
- O diretório raiz do Ideal Mesh não tem arquivo `LICENSE`/`COPYING` neste commit. É necessário definir a licença pretendida para avaliar compatibilidade e política de contribuições; isto não é parecer jurídico.
- Cargo baixou arquivos de crate para o cache local ao resolver os três grafos; nenhum código foi importado para o Ideal Mesh, compilado ou executado. Nenhum teste, build script, fuzz, benchmark ou binário upstream foi executado.
- Continuam pendentes: inspeção de licença por arquivo, mapeamento de features/alvos para runtime, geração/verificação de SBOM e revisão humana.

Nenhuma nota foi atribuída e nenhum candidato foi escolhido ou integrado. A matriz permanece N/D; gate A00 pendente.
