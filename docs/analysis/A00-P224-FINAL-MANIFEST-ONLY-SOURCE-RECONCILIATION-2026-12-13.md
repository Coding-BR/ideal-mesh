# A00 P224 — reconciliação dos 18 crates manifest-only

Data: 13/12/2026.

## Objetivo e escopo

Investigar os 18 archives restantes entre os casos P222 sem marcador além da declaração Cargo no recorte de README/header. `bitcoin-io@0.1.101`, também desse grupo, já foi incluído na reconciliação P223. O [CSV P224](sbom/A00-P224-FINAL-MANIFEST-ONLY-SOURCE-RECONCILIATION-2026-12-13.csv) registra versão, perfil, hash, pin, caminho do pacote, assets encontrados e comparação dos arquivos selecionados.

## Método

Os 18 arquivos `.crate` vieram do cache local usado nos snapshots P219/P220. Seus SHA-256 conferem com os registros P222 (18/18). Todos os commits e caminhos de source vieram de `.cargo_vcs_info.json`; consultei os sete repositórios nos commits fixados, sem executar código. A varredura de nomes incluiu `LICENSE`, `COPYING`, `NOTICE` e variantes usuais, também verificando nomes com espaços iniciais e assets em diretórios ancestrais do package path.

Comparei os blobs upstream com `Cargo.toml.orig`, README e `src/lib.rs` presentes nos archives. A README de `custom_debug_derive` resolve para `../README.md`, como declara o manifest original. No total, 44/45 arquivos selecionados são idênticos byte a byte ao blob fixado; o único restante (`match-lookup/src/lib.rs`) é igual após normalizar LF/CRLF, sem outra diferença textual. Os 18 archives foram extraídos para confirmar que nenhum contém caminho convencional de licença/notice.

## Resultado dos sources

| Source fixado | Crates | Assets no source fixado | Situação no `.crate` |
|---|---|---|---|
| [asn1-rs, `a20e5f73`](https://github.com/rusticata/asn1-rs/tree/a20e5f7319c896737ad0f2557037817b91ad854f) | `asn1-rs-impl@0.2.0` | `LICENSE-APACHE` e `LICENSE-MIT` na raiz, conforme `MIT/Apache-2.0`. | Ambos ausentes. |
| [Wasmtime, `4a166e80`](https://github.com/bytecodealliance/wasmtime/tree/4a166e807614dfd4fd21a7deff9b53983e1b7651) | `cranelift-assembler-x64-meta`, `cranelift-assembler-x64`, `cranelift-bitset`, `cranelift-isle`, `cranelift-srcgen`, `pulley-interpreter`, `pulley-macros`, `wasmtime-internal-component-util`, `wasmtime-internal-core`, `wasmtime-internal-jit-icache-coherence`, `wasmtime-internal-versioned-export-macros` (`0.135.11`/`48.0.11` conforme CSV) | `LICENSE` na raiz, Apache-2.0 com texto da exceção LLVM; `cranelift/isle/LICENSE` repete o mesmo blob para o subtree Isle. | A licença raiz e a cópia Isle não acompanham os archives. |
| [smol-base-x, `52a92782`](https://github.com/mriise/smol-base-x/tree/52a9278249565b0dad80c27e9cb8470272bf7c2d) | `match-lookup@0.1.2` | Arquivo na raiz chamado literalmente ` LICENSE` (um espaço inicial), cujo texto começa com “MIT License”. | Ausente. O nome atípico explica por que uma busca por nome convencional não o encontraria. |
| [base256emoji, `f7cf4ae2`](https://github.com/Jorropo/base256emoji/tree/f7cf4ae2c15123376d6634ca7aed005034b396ec), [base45, `b9959a71`](https://github.com/opendevtools/base45/tree/b9959a71143e0bd7b5f6ce547fe3c65f2031ad97), [convert-case, `300d9eef`](https://github.com/rutrum/convert-case/tree/300d9eef9e8c970e15f324afbc3df8b6a4ebbf71), [custom_debug, `5e3d9880`](https://github.com/panicbit/custom_debug/tree/5e3d98809be2b621160122720828b69ac9d335c2) | `base256emoji@1.0.2`, `base45@3.2.0`, `convert_case@0.4.0`, `custom_debug@0.6.2`, `custom_debug_derive@0.6.2` | Nenhum arquivo convencional de licença/notice foi encontrado nas árvores fixadas. | Também sem caminho convencional nos archives; os manifests declaram suas expressões de licença. |

P224 fecha a consulta de source para os 18 casos finais do grupo manifest-only. Somado ao `bitcoin-io` resolvido em P223 e aos 16 casos com marcadores adicionais rastreados ali, todos os 35 archives de P222 agora têm source pin consultado. Junto dos seis casos P221, a checagem documental de source alcança os 41 archives sem caminho convencional inventariados em P220. Isso não equivale a revisão das obrigações de distribuição.

## Limites e continuidade

Um arquivo de licença na árvore do repositório não prova que foi incluído ou entregue ao consumidor; a ausência de um nome convencional também não prova ausência de concessão de direitos. O caso `match-lookup` demonstra ainda que nomes inesperados podem escapar a filtros simples. Os pins VCS e as comparações de arquivos não autenticam a cadeia de publicação nem substituem revisão humana/jurídica.

Não houve build, teste, benchmark, compilação ou execução de candidato. Nenhuma dependência, nota, seleção ou arquitetura mudou. Gate A00 permanece PENDENTE; seguem necessários revisar a distribuição planejada, os demais candidatos/perfis e as decisões de arquitetura, testes e fallback.
