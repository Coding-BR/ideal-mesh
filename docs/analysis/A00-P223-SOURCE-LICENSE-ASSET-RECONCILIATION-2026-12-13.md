# A00 P223 — reconciliação de assets de licença nos sources dos crates

Data: 13/12/2026.

## Objetivo e escopo

Verificar, nos commits fixados, os assets de licença citados ou sugeridos pelos 16 archives com marcador adicional em P222. Incluí `bitcoin-io@0.1.101` junto de `bitcoin_hashes@0.14.101`: ambos não têm `.cargo_vcs_info.json`, compartilham o source rust-bitcoin e declaram CC0. O [CSV P223](sbom/A00-P223-SOURCE-LICENSE-ASSET-RECONCILIATION-2026-12-13.csv) registra os 17 crates, commits, paths, blobs e checksums dos archives.

## Método

Para 15 crates, o SHA e `path_in_vcs` vieram de `.cargo_vcs_info.json`; os repositórios foram buscados nos commits completos e as árvores consultadas sem executar código. Para os dois crates bitcoin, o archive não fornece SHA de VCS: consultei as tags [`bitcoin_hashes-0.14.101`](https://github.com/rust-bitcoin/rust-bitcoin/tree/bitcoin_hashes-0.14.101) e [`bitcoin-io-0.1.101`](https://github.com/rust-bitcoin/rust-bitcoin/tree/bitcoin-io-0.1.101), que resolvem ao mesmo commit `a010f1e9fd7752ee5e7ca60a909d32a58e0d3297`. As páginas [Docs.rs de bitcoin_hashes](https://docs.rs/crate/bitcoin_hashes/0.14.101/source/) e [bitcoin-io](https://docs.rs/crate/bitcoin-io/0.1.101/source/) confirmam as páginas de source dessas versões.

Comparei hashes Git dos `Cargo.toml.orig`, `README.md` e `src/lib.rs` empacotados com os blobs do source fixado: 51/51 arquivos selecionados coincidem. Para os dois crates bitcoin, comparei também os demais arquivos de source publicados: os 20/20 arquivos correspondentes de `bitcoin_hashes` e 8/8 de `bitcoin-io` coincidem com a tag; cada archive contém ainda um `Cargo.lock` sem caminho equivalente na árvore daquele crate. O `Cargo.toml` gerado e `.cargo_vcs_info.json` não foram tratados como arquivos originais de source.

Todos os 17 archives continuam sem caminho convencional de licença/notice em P220; seus SHA-256 estão no CSV P223 e coincidem com os valores P219/P222.

## Resultado por source

| Source fixado | Crates | Assets legais na árvore fixada | Relação com o archive |
|---|---|---|---|
| rust-bitcoin, commit `a010f1e9` | `bitcoin_hashes@0.14.101`, `bitcoin-io@0.1.101` | `LICENSE` na raiz, texto CC0 1.0; os arquivos incluem SPDX CC0 no `src/lib.rs` de `bitcoin_hashes`. | O `LICENSE` não aparece em nenhum dos dois `.crate`. Os tags de versão e comparação de arquivos sustentam o pin externo apesar da ausência de `.cargo_vcs_info.json`. |
| const-str, commit `a549b51` | `const-str@0.4.3` | `LICENSE` na raiz, MIT. | README aponta a `./LICENSE`, que existe no source e falta no archive. |
| rust-delegate, commit `b129d4c` | `delegate@0.13.5` | `LICENSE-APACHE` e `LICENSE-MIT` na raiz. | O README nomeia ambos; nenhum acompanha o archive. |
| FlatBuffers, commits `a2cd1ea3` e `7e163021` | `flatbuffers@24.12.23`, `flatbuffers@25.12.19` | `LICENSE` Apache-2.0 na raiz do monorepo; não há `rust/flatbuffers/LICENSE` no commit. | Os headers da crate identificam Apache-2.0, mas o texto completo no root não está no archive. |
| if-watch, commit `f6271229` | `if-watch@3.2.2` | Nenhum caminho convencional de licença/notice encontrado na árvore fixada; Cargo e README declaram `MIT OR Apache-2.0`. | A mesma declaração está no archive, sem texto integral no source ou pacote. |
| Rust Nostr, commits `c1a24383`, `eac2a5af`, `837df0fd`, `a86ce27c` | `nostr-database@0.44.0`, `nostr-gossip@0.44.0`, `nostr-relay-pool@0.44.3`, `nostr-sdk@0.44.1`, `nostr@0.44.8` | `LICENSE` MIT na raiz; o blob é `875b551f99d19df8f7fbc34b8ba686eb1c8a0512` nos quatro commits. | Os READMEs referenciam `../../LICENSE`; os archives não incluem esse arquivo. Headers e READMEs mantêm aviso textual MIT. |
| OpenTelemetry Rust, commits `284a37d9` e `ec289cb3` | `opentelemetry_sdk@0.32.1`, `opentelemetry-http@0.32.0`, `opentelemetry-otlp@0.32.0`, `opentelemetry@0.32.0` | `LICENSE` Apache-2.0 na raiz do repositório; blob `261eeb9e9f8b2b4b0d119366dda99c6fd7d35c64`. | O archive não inclui a licença. O badge README aponta para `<subdiretório-do-crate>/LICENSE`, caminho ausente no commit fixado; o arquivo completo está na raiz do source. |
| yasna, commit `b7e65f9a` | `yasna@0.5.2` | `LICENSE-APACHE` e `LICENSE-MIT` na raiz. | README/header declaram a licença dupla, mas os textos não acompanham o archive. |

Em 16 dos 17 crates, os commits consultados têm um ou mais arquivos integrais de licença que faltam nos archives. `if-watch` não apresentou arquivo integral de licença na árvore upstream examinada nem no crate. Isso é uma lacuna de documentação/empacotamento a revisar, não conclusão de incompatibilidade ou inexistência de concessão de direitos.

## Limites e continuidade

Os campos de VCS dentro do archive são metadata fornecida pelo publicador; a comparação de arquivos selecionados aumenta a correspondência observada, mas não autentica o publicador. Para bitcoin, o tag e a igualdade dos arquivos de source oferecem uma referência independente, mas não verifiquei identidade criptográfica do signatário do tag. A análise não valida cadeia de copyright, obrigações de distribuição ou compatibilidade jurídica.

Não houve build, teste, benchmark, compilação ou execução de candidato. Nenhuma dependência, nota, seleção ou arquitetura mudou. Gate A00 permanece PENDENTE; dos 19 casos de P222 sem marcador adicional, `bitcoin-io` foi reconciliado aqui junto de `bitcoin_hashes`, restando 18 para análise. Também seguem pendentes os demais candidatos/perfis e a revisão humana da distribuição pretendida.
