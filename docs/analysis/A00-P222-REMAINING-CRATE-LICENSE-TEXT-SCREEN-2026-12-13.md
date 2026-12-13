# A00 P222 — triagem de texto nos outros 35 archives sem caminho legal

Data: 13/12/2026.

## Objetivo e escopo

Dar sequência ao inventário P220 depois da reconciliação dos seis casos de interesse em P221. Este recorte cobre os outros 35 archives Cargo únicos sem caminho convencional de licença/notice: dez dependências do perfil FIPS `v0.5.3`, 18 do Freenet `v0.2.177` e sete do perfil rust-libp2p `v0.57.1` Noise+QUIC. O [CSV P222](sbom/A00-P222-REMAINING-35-CRATE-LICENSE-TEXT-SCREEN-2026-12-13.csv) registra os archives, declarações, hashes, metadados VCS e os marcadores encontrados; seu SHA-256 normalizado LF é `40e13e56803b14553d2ad08e1654de876ce2b4d053f50b0d45b8789227dd8d60`.

## Método

Os 35 purls foram derivados do CSV P220, deduplicados e excluídos os seis pacotes já tratados em P221. O SHA-256 de cada archive foi recalculado e comparado ao P220/P219: todos os 35 coincidem. As declarações `license` dos `Cargo.toml` incluídos nos archives também foram comparadas ao valor preservado pelo SBOM: 35/35 coincidem.

O scan leu os manifests Cargo e READMEs completos, além das primeiras 50 linhas de `src/lib.rs` quando presente, procurando identificadores SPDX, copyright e indicações textuais explícitas de licença. Nenhum archive foi extraído em diretório ou executado; os arquivos foram lidos via `TarReader`. O scan não varreu todos os módulos Rust, dependências embutidas, imagens dos badges ou destinos de links externos.

## Resultado

| Perfil do SBOM | Sem caminho legal em P220, após P221 | Com marcador README/header além do manifest | Sem marcador além do manifest no escopo lido |
|---|---:|---:|---:|
| FIPS `v0.5.3` | 10 | 6 | 4 |
| Freenet `v0.2.177` | 18 | 7 | 11 |
| rust-libp2p `v0.57.1`, Noise+QUIC | 7 | 3 | 4 |
| **Total** | **35** | **16** | **19** |

### Dezesseis archives com marcador adicional

| Pacote(s) | Evidência encontrada no archive | Limite da evidência |
|---|---|---|
| `bitcoin_hashes@0.14.101` | `src/lib.rs` começa com `SPDX-License-Identifier: CC0-1.0`. | Header identifica um termo, mas não acompanha texto integral de licença. |
| `const-str@0.4.3` | Badge README diz MIT e seu destino é `./LICENSE`. | O arquivo apontado não aparece no archive segundo P220; o destino não foi aberto. |
| `delegate@0.13.5` | README diz “Licensed under either” Apache-2.0 ou MIT e referencia `LICENSE-APACHE`/`LICENSE-MIT`. | Os dois caminhos não aparecem no archive segundo P220. |
| `flatbuffers@24.12.23`, `flatbuffers@25.12.19` | Cabeçalho de `src/lib.rs` contém copyright Google e declaração Apache-2.0. | Aviso por arquivo, sem texto integral Apache no archive. |
| `if-watch@3.2.2` | Seção License no README declara `MIT OR Apache-2.0`. | Declaração textual; sem caminho convencional no archive. |
| `nostr-database@0.44.0`, `nostr-gossip@0.44.0`, `nostr-relay-pool@0.44.3`, `nostr-sdk@0.44.1`, `nostr@0.44.8` | READMEs dizem MIT e apontam a `../../LICENSE`; `src/lib.rs` inclui avisos de copyright e “Distributed under the MIT software license”. | A referência README sai da raiz do crate; o arquivo não acompanha esses archives. |
| `opentelemetry_sdk@0.32.1`, `opentelemetry-http@0.32.0`, `opentelemetry-otlp@0.32.0`, `opentelemetry@0.32.0` | Badge README rotulado LICENSE aponta para um `LICENSE` por crate no repositório upstream. | São destinos HTTPS externos; o conteúdo e o commit de destino não foram consultados nesta etapa. |
| `yasna@0.5.2` | README declara licença dupla MIT/Apache-2.0; `src/lib.rs` contém copyright e cabeçalho Apache/MIT. | Indicação e notice no pacote; não há texto integral convencional no archive. |

Os outros 19 são `asn1-rs-impl`, `base256emoji`, `base45`, `bitcoin-io`, `convert_case`, `cranelift-assembler-x64-meta`, `cranelift-assembler-x64`, `cranelift-bitset`, `cranelift-isle`, `cranelift-srcgen`, `custom_debug_derive`, `custom_debug`, `match-lookup`, `pulley-interpreter`, `pulley-macros`, `wasmtime-internal-component-util`, `wasmtime-internal-core`, `wasmtime-internal-jit-icache-coherence` e `wasmtime-internal-versioned-export-macros`. No escopo textual selecionado, não apareceu marcador explícito no README ou no header inicial de `src/lib.rs`; os manifests Cargo continuam declarando licença. Isso não prova ausência de notices em outros módulos, subdiretórios, arquivos não convencionais ou documentação externa.

Os archives `bitcoin_hashes@0.14.101` e `bitcoin-io@0.1.101` não têm `.cargo_vcs_info.json`. Seus manifests preservam uma URL de repositório, mas o archive não fixa um SHA de source; os outros 33 contêm SHA/path de VCS. Esses campos são metadata do archive, não atestado de publicação.

## Conclusão e próximos passos

P220 continua correto ao classificar os 35 sem caminhos de licença/notices reconhecidos; P222 acrescenta marcadores textuais e referências externas, sem transformar links ou identificadores em prova de completude ou compatibilidade. Os links do `const-str`, `delegate` e Rust Nostr apontam para arquivos que não estão no archive; os badges OpenTelemetry apontam para fora do archive. A próxima reconciliação deve fixar os sources desses grupos e conferir os assets nos commits indicados, priorizando os links a arquivos ausentes. Bitcoin precisa de uma referência de source independente porque os archives não registram commit.

Não houve build, teste, benchmark, compilação ou execução de candidato. Nenhuma dependência, nota, seleção ou arquitetura mudou. Gate A00 permanece PENDENTE; distribuição e revisão humana continuam por fazer.
