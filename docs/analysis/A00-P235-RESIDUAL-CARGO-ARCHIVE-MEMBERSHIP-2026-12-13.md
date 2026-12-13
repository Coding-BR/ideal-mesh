# A00 P235 — diferenças residuais de membros nos archives Cargo

Data: 13/12/2026. Estado: oito pins reavaliados; a equivalência de membros ainda não foi demonstrada para nenhum dos oito; Gate A00 permanece PENDENTE.

## Objetivo e método

P235 reexecuta a comparação P233 para os oito candidatos restantes após a reconciliação de submódulos P234: `ring`, `tracing`, `bech32` 0.11.1/0.12.0, `bs58`, `lru-slab` e os dois commits candidatos de `symlink` 0.1.0. Os SHA-256 dos archives Cargo foram recalculados e conferidos com P219/P231 antes da comparação. O source foi empacotado dos commits fixados usando `cargo package --no-verify`; o fetch de submódulos foi habilitado explicitamente e HTTPS-only, embora nenhum dos oito commits registre submódulos.

Nenhum teste, build script ou código dos candidatos foi executado. A ferramenta própria foi compilada/checadas em Rust 1.100.1 Linux; o linker MSVC não está instalado no host Windows. O container de auditoria recebeu Git temporariamente para o fetch; a imagem foi descartada ao fim da execução.

## Resultado agregado

- 8 candidatos, 430 arquivos de source com caminho comum e 430/430 bytes idênticos.
- 0 diferenças de conteúdo nos caminhos comuns; 0 falhas de empacotamento, pins indisponíveis ou submódulos ausentes.
- 155 membros presentes no `.crate` publicado e ausentes do archive recriado; 14 presentes no archive recriado e ausentes do `.crate`.
- 24 entradas geradas pelo Cargo; metadata VCS recriado coincidiu em 8/8. Um archive registra `dirty=true`, o de `ring@0.17.14`.
- Todos os oito permanecem com status `source-content-or-membership-differs`, pois a comparação exige igualdade também do conjunto de arquivos. Portanto, P235 não declara equivalência completa nem explica a origem de todos os membros exclusivos.

| PURL | Commit fixado | Arquivos comuns iguais | Só no `.crate` | Só no archive recriado |
| --- | --- | ---: | ---: | ---: |
| `ring@0.17.14` | `2723abbca9e83347d82b056d5b239c6604f786df` | 282 | 106 | 0 |
| `tracing@0.1.44` | `2d55f6faf9be83e7e4634129fb96813241aac2b8` | 41 | 49 | 0 |
| `bech32@0.11.1` | `9f9e4b198bdca79ff42c91952e94627c6c35e88f` | 29 | 0 | 3 |
| `bech32@0.12.0` | `50a11bf10734434598385b9c19f1d3856fa9ed4f` | 31 | 0 | 6 |
| `bs58@0.5.1` | `7d3c9282d2595612e5474df93dd0e017db9b684f` | 21 | 0 | 1 |
| `lru-slab@0.1.2` | `bc52d2102cb496fb9074731d3ab590e9b24bed1e` | 6 | 0 | 1 |
| `symlink@0.1.0` | `06fb69dc5a091e85c53b57b8f9b56c88cdc346b8` | 10 | 0 | 2 |
| `symlink@0.1.0` | `f9fef0c05d2594bcfa763810046a473403d1cb53` | 10 | 0 | 1 |

### Membros exclusivos observados

Os 106 membros archive-only de `ring` ficam em `pregenerated/`: 69 `.S`, 17 `.asm`, 17 `.o`, dois `.h` e um `.inc`. O archive traz `archive_vcs_dirty=true`; isso é evidência de árvore marcada dirty no metadata do pacote, mas não prova qual operação introduziu cada arquivo. O checkout fixado sem submódulos não recriou esses membros.

Os 49 membros archive-only de `tracing` são `test-macros/bin/macro-results.sh` e 48 arquivos `.rs` de `test-macros/tests/`. O metadata VCS do archive está presente, mas não registra o campo dirty. A origem desses arquivos também permanece sem explicação nesta etapa.

Os 14 membros que apareceram apenas no archive recriado estão listados por caminho e hash no CSV por arquivo. São workflows de `bech32`, `.gitignore` em `bech32`/`lru-slab`, `foo` em `bs58`, e `Cargo.toml.orig`/`appveyor.yml` nas duas trees candidatas de `symlink`. P235 registra a diferença de membros observada sem atribuir uma causa de empacotamento não demonstrada.

O follow-up [P236](A00-P236-RING-TRACING-ARCHIVE-EXTRA-FILES-2026-12-13.md) encontrou uma explicação de geração fortemente compatível com os arquivos `pregenerated/` de `ring` e um issue upstream aberto que relata os arquivos `test-macros` de `tracing`. [P241](A00-P241-TRACING-0.1.44-PUBLICATION-PATH-2026-12-13.md) acrescentou a cronologia/workflows públicos de `tracing`; [P242](A00-P242-RING-0.17.14-PUBLICATION-PATH-2026-12-13.md), a cronologia exata e o inventário do workflow público de `ring`. Ambos reforçam hipóteses de preparação local, sem log ou recibo do publicador; os 155 membros archive-only continuam diferenças reais frente aos pins. O follow-up [P237](A00-P237-CARGO-REGENERATED-MEMBERS-CLASSIFICATION-2026-12-13.md) separou os 14 registros regenerated-only: dez caminhos ocultos, dois manifests originais copiados pelo Cargo e dois arquivos source que P238/P239 depois explicaram fortemente por cronologia/mecanismo. As contagens brutas e hashes P235 permanecem inalterados; equivalência integral continua não demonstrada.

## Reprodução

Com o cache Cargo de P219 disponível em `CARGO_ARCHIVE_DIR`:

```text
cargo run --locked -p mesh-architecture -- atlas cargo-sourcecompare docs/analysis/sbom 2026-12-13 CARGO_ARCHIVE_DIR \
  docs/analysis/sbom/A00-P219-REGISTRY-ARCHIVE-CHECKSUMS-2026-12-13.csv \
  docs/analysis/sbom/A00-P225-UPSTREAM-DEPENDENCY-NODES-2026-12-13.csv \
  docs/analysis/sbom/A00-P231-CARGO-ARCHIVE-SOURCE-PINS-2026-12-13.csv \
  --purl pkg:cargo/ring@0.17.14 \
  --purl pkg:cargo/tracing@0.1.44 \
  --purl pkg:cargo/bech32@0.11.1 \
  --purl pkg:cargo/bech32@0.12.0 \
  --purl pkg:cargo/bs58@0.5.1 \
  --purl pkg:cargo/lru-slab@0.1.2 \
  --purl pkg:cargo/symlink@0.1.0 \
  --fetch-submodules --report-id P235
```

## Artefatos e hashes

- [CSV por candidato](sbom/A00-P235-CARGO-UPSTREAM-CONTENT-COMPARISON-2026-12-13.csv)
- [CSV por arquivo](sbom/A00-P235-CARGO-UPSTREAM-CONTENT-FILES-2026-12-13.csv)
- [Resumo JSON](sbom/A00-P235-CARGO-UPSTREAM-CONTENT-SUMMARY-2026-12-13.json)
- [Implementação Rust](../../tools/mesh-architecture/src/dependency_atlas/source_compare.rs) e [CLI](../../tools/mesh-architecture/src/main.rs)

| Arquivo | SHA-256 |
| --- | --- |
| CSV por candidato | `66e7103128cb751076cf3e8b20bea45e272d010c3f575ea38daf95565d5efe93` |
| CSV por arquivo | `f4ce18a761773ef968e5a8a6f540147f9f1b3bfb71dbbb427897baf5df25fb7f` |
| Resumo JSON | `cc28249f3578bfe37d4bd69d1476c0f1d8e6ed2fcdf425b090271c3e1cabdfc5` |

`cargo fmt --check` e `cargo check --locked -p mesh-architecture` passaram no container Rust 1.100.1. A checagem local no Windows não foi possível porque `link.exe` está ausente. Nenhum teste foi executado. A mudança afeta a CLI documental de auditoria e os registros P235: **sem mudança de arquitetura**, sem alteração de snapshot ou escolha de dependência. A origem dos 155 arquivos extras do registry, os 14 arquivos source-only, os três manifests com metadata diferente, 13 falhas de empacotamento e três commits indisponíveis permanecem pendentes; Gate A00 segue PENDENTE.
