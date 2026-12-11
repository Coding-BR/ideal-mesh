# A00 P28 — triagem dos scripts transitivos de build

Data: 11/12/2026

Estado: busca estática heurística nos scripts transitivos dos três perfis P25. Serve para priorizar a leitura manual e registrar ferramentas do host; não é revisão de código completa nem autorização para compilar.

## Resultado do marcador estático

Os scripts listados em P27 foram pesquisados por usos textuais de `Command::new`/`std::process::Command` e APIs comuns de compilação nativa (`cc::Build`, `cmake::Config`, `pkg_config::Config`, `bindgen::Builder`, NASM). Um script podia corresponder a mais de um grupo. Menções em comentário contam; presença do marcador não prova execução, ausência não prova que não haja subprocesso indireto.

| Perfil P25 | Scripts `custom-build` associados | Com marcador de subprocesso | Com marcador de ferramenta nativa |
|---|---:|---:|---:|
| FIPS defaults | 44 | 18 | 5 |
| Freenet defaults | 56 | 22 | 6 |
| rust-libp2p `noise,quic` sem defaults | 28 | 12 | 2 |

O scanner foi temporário, com Python padrão, e não foi adicionado ao produto. Os dados que sustentam os perfis/versões e checksums estão nos [SBOMs P25](A00-P25-CARGO-SBOM-SNAPSHOTS-2026-12-11.md). As fontes do registry estavam presentes no cache local, mas nem todos os 128 scripts foram lidos individualmente.

## Dependências de host destacadas

- **FIPS:** `rustables 0.8.8` chama Bindgen para gerar bindings de headers Linux; `libdbus-sys 0.2.7` consulta `pkg-config` para `dbus-1`; `ring 0.17.14` e `secp256k1-sys 0.10.1` usam compilação nativa. O laboratório deve fixar versões de Rust, Clang/libclang, headers D-Bus e compiladores antes de tentar o perfil. A disponibilidade de `pkg-config`/headers na máquina local não foi examinada.
- **Freenet:** scripts de `tikv-jemalloc-sys`, `zstd-sys`, `lzma-sys`, `ring` e `blake3` sinalizam uso de C/build nativo; `wasmtime`/Cranelift adicionam geração de código e invocações de build. A matriz exata de toolchain, seleção entre biblioteca do sistema e código incluído, e parâmetros que mudam por ambiente continuam sem verificação. A compilação tende a ser substancial; não há medição ou prova de build reproduzível.
- **rust-libp2p:** `aws-lc-sys 0.45.0` usa builder CMake/subprocesso e `ring 0.17.14` contém etapa de compilação nativa. O laboratório deve registrar CMake e compilador C, arquitetura e flags. `aws-lc-sys` domina a leitura pendente deste perfil.

## Interpretação

Esses itens explicam por que `cargo tree --offline --locked` sozinho não basta para validar portabilidade nem reprodutibilidade. Scripts de build fazem parte do código executado durante uma compilação; a triagem sugere quais toolchains e fontes nativas precisam de revisão prévia. Nenhum comando `cargo build`, teste, CMake, Bindgen, `pkg-config`, Docker ou instalador foi executado neste trabalho.

A próxima leitura deve inspecionar linha a linha os scripts nativos acima e os 128 scripts `custom-build` associados, comparar dependências vendorizadas com toolchains do host e revisar CI/workflows do SHA escolhido. Só depois se define um laboratório descartável e registra-se a execução. A saída segue parcial; sem pontuação, adoção ou alteração de arquitetura. Gate A00 permanece PENDENTE.
