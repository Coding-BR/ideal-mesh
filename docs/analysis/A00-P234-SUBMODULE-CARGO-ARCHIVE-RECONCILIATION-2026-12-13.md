# A00 P234 — reconciliação de submódulos nos archives Cargo

Data: 13/12/2026. Estado: sete diferenças de membros do P233 reconciliadas; Gate A00 permanece PENDENTE.

## Objetivo e escopo

P233 encontrou arquivos presentes nos `.crate` publicados que não estavam nos archives recriados a partir do checkout principal de sete commits. P234 verificou se esses arquivos pertencem a submódulos Git registrados nos mesmos commits e se o archive de cada crate é reproduzido quando os gitlinks fixados são carregados.

O comando `atlas cargo-sourcecompare` agora aceita vários `--purl` e uma opção explícita `--fetch-submodules`. O probe executou sete PURLs em sete repositórios. Os arquivos `.gitmodules` dos commits registram os seguintes submódulos:

| Crate | Commit principal | Gitlink(s) verificado(s) |
| --- | --- | --- |
| `aws-lc-sys@0.45.0` | `7943223c99d909bc399bdf1b856821bb04f1f3c5` | `aws-lc-sys/aws-lc` → `02561621ffa4cf17c0c4f70bc11a82df36b42ae9`; o mesmo repositório também fixa `aws-lc-fips-sys/aws-lc` → `94879dc3808d3c4ff0af5dd2b9a2a28765eba1bd` ([`.gitmodules`](https://github.com/aws/aws-lc-rs/blob/7943223c99d909bc399bdf1b856821bb04f1f3c5/.gitmodules)) |
| `bluer@0.17.4` | `8072d9cc6d034f1bfc464dda338d19a14f9badaf` | `bluer/bluetooth-numbers-database` → `09463ee09e254d52b4f5055b16084c95df8230d4` ([`.gitmodules`](https://github.com/bluez/bluer/blob/8072d9cc6d034f1bfc464dda338d19a14f9badaf/.gitmodules)) |
| `libdbus-sys@0.2.7` | `3ead70d4603d082acde878d716a2b70cebcee2e5` | `libdbus-sys/vendor/dbus` → `8501a73dfe923ad273229b7c45925d4abe4cca7e` ([`.gitmodules`](https://github.com/diwic/dbus-rs/blob/3ead70d4603d082acde878d716a2b70cebcee2e5/.gitmodules)) |
| `lzma-sys@0.1.20` | `f68a0980b0a478a54b3f069c643867853dac4ed9` | `lzma-sys/xz-5.2` → `2327a461e1afce862c22269b80d3517801103c1b` ([`.gitmodules`](https://github.com/alexcrichton/xz2-rs/blob/f68a0980b0a478a54b3f069c643867853dac4ed9/.gitmodules)) |
| `opentelemetry-proto@0.32.0` | `ec289cb3c6f8260951699c51df968560943c1451` | `opentelemetry-proto/src/proto/opentelemetry-proto` → `ca839c51f706f5d53bfb46f06c3e90c3af3a52c6` ([`.gitmodules`](https://github.com/open-telemetry/opentelemetry-rust/blob/ec289cb3c6f8260951699c51df968560943c1451/.gitmodules)) |
| `tikv-jemalloc-sys@0.6.1+5.3.0-1-ge13ca993e8ccb9ba9847cc330696e02839f328f7` | `df5934f67d7b462b431f7fe9658952178c2bf2f4` | `jemalloc-sys/jemalloc` → `09ad115bc02db60cc9d9338cf0067074d3135fb4` ([`.gitmodules`](https://github.com/tikv/jemallocator/blob/df5934f67d7b462b431f7fe9658952178c2bf2f4/.gitmodules)) |
| `zstd-sys@2.0.16+zstd.1.5.7` | `434ca4cb364e8a81846a2d99d430977e07b15a52` | `zstd-safe/zstd-sys/zstd` → `f8745da6ff1ad1e7bab384bd1f9d742439278e99` ([`.gitmodules`](https://github.com/gyscos/zstd-rs/blob/434ca4cb364e8a81846a2d99d430977e07b15a52/.gitmodules)) |

## Resultado

- Os sete commits principais e todos os gitlinks foram carregados; o `git submodule status --recursive` confirmou cada submódulo no SHA registrado pelo commit principal.
- Os sete archives recriados coincidiram byte a byte com os `.crate` publicados em 3.490 arquivos de source. Não houve arquivos extras, ausentes ou com conteúdo diferente.
- As 3.281 entradas que P233 havia encontrado somente nos archives publicados para esses sete crates foram explicadas pelos submódulos fixados. Os sete candidatos agora têm status `source-matches-byte-for-byte`.
- O follow-up [P235](A00-P235-RESIDUAL-CARGO-ARCHIVE-MEMBERSHIP-2026-12-13.md) reavaliou os oito pins restantes de `ring`, `tracing`, `bech32`, `bs58`, `lru-slab` e `symlink`: os 430 arquivos com caminho comum coincidem, mas permanecem 155 membros archive-only e 14 source-only. Os três manifests com metadata diferente, 13 falhas de empacotamento e três commits indisponíveis também continuam pendentes.

## Segurança e reprodução

O fetch de submódulos só ocorre com `--fetch-submodules`. O Git temporário permite HTTPS e bloqueia os demais protocolos, usa helper de credenciais vazio e aponta hooks para um diretório vazio. O update usa `--checkout`, `--recursive` e os gitlinks do commit principal; o comando confere o status recursivo antes de empacotar. O archive mantém as validações de caminho e expansão de P233. Nenhum código ou build script de candidato foi executado.

Da raiz do repositório, com o cache Cargo e os CSVs P219/P225/P231 disponíveis:

```text
cargo run --locked --manifest-path tools/mesh-architecture/Cargo.toml -- atlas cargo-sourcecompare docs/analysis/sbom 2026-12-13 CARGO_ARCHIVE_DIR \
  docs/analysis/sbom/A00-P219-REGISTRY-ARCHIVE-CHECKSUMS-2026-12-13.csv \
  docs/analysis/sbom/A00-P225-UPSTREAM-DEPENDENCY-NODES-2026-12-13.csv \
  docs/analysis/sbom/A00-P231-CARGO-ARCHIVE-SOURCE-PINS-2026-12-13.csv \
  --purl pkg:cargo/aws-lc-sys@0.45.0 \
  --purl pkg:cargo/bluer@0.17.4 \
  --purl pkg:cargo/libdbus-sys@0.2.7 \
  --purl pkg:cargo/lzma-sys@0.1.20 \
  --purl pkg:cargo/opentelemetry-proto@0.32.0 \
  --purl pkg:cargo/tikv-jemalloc-sys@0.6.1%2B5.3.0-1-ge13ca993e8ccb9ba9847cc330696e02839f328f7 \
  --purl pkg:cargo/zstd-sys@2.0.16%2Bzstd.1.5.7 \
  --fetch-submodules
```

## Artefatos e verificações

- [CSV por candidato](sbom/A00-P234-CARGO-UPSTREAM-CONTENT-COMPARISON-2026-12-13.csv) — commits principais, status dos gitlinks e comparação agregada.
- [CSV por arquivo](sbom/A00-P234-CARGO-UPSTREAM-CONTENT-FILES-2026-12-13.csv) — 3.511 registros, incluindo 21 membros gerados pelo Cargo.
- [Resumo JSON](sbom/A00-P234-CARGO-UPSTREAM-CONTENT-SUMMARY-2026-12-13.json) — hashes de insumos e saídas, escopo e contagens.
- [Implementação Rust](../../tools/mesh-architecture/src/dependency_atlas/source_compare.rs) e [despacho da CLI](../../tools/mesh-architecture/src/main.rs).

Hashes SHA-256 desta execução:

| Arquivo | SHA-256 |
| --- | --- |
| CSV por candidato | `13b7043c3507d7d1e4229306aa4ff23fb634570faa5ab8244d2b3aca1705092a` |
| CSV por arquivo | `6a73218a9cc2510203ad3beaba9e184f8fbe96e8bded1bd10df577dce2f4205c` |
| Resumo JSON | `5b27381ba8a716369f38d9cbe81b853db77420230eac71fe43d2330554a45f4f` |

`cargo fmt --check` e `cargo check --locked -p mesh-architecture` em `rust:1.100.1-slim` passaram. `cargo test` não foi executado. A mudança afeta somente a ferramenta de auditoria e sua CLI: **sem mudança de arquitetura**, sem escolha de dependência e sem alteração de snapshot. O resultado reconcilia estes sete archives com os commits e submódulos fixados; não autentica o publicador nem conclui o Gate A00.
