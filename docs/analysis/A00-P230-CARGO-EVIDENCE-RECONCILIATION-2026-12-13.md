# A00 P230 — reconciliação reproduzível de checksums e caminhos legais

Data: 13/12/2026. Estado: camada de evidência por associação pacote/perfil gerada pela ferramenta Rust.

## Objetivo e escopo

P230 transforma os cruzamentos P219/P220 com os três SBOMs CycloneDX em uma etapa reproduzível. O comando `atlas cargo-evidence` lê os mesmos perfis usados no P228, mais os CSVs de hashes de archive e de caminhos de licença/notices. Um parser CSV Rust trata campos citados, vírgulas, aspas duplicadas, BOM e finais de linha CRLF/LF; as tabelas são indexadas pela chave exata perfil+purl. Nenhuma dependência Cargo foi adicionada.

Para cada associação, o comando exige cobertura única P220 e cobertura P219 para componentes não raiz. Em registry, confirma que hash do lockfile, hash do archive P219, hash CycloneDX e `sha256` P220 coincidem. Para workspace e raízes, verifica a classificação de escopo e a ausência de hash de archive. A saída preserva separadamente licença declarada no CycloneDX e a declaração/caminhos inventariados por P220, sem inferir equivalência ou obrigação jurídica.

## Artefatos

- [CSV P230 por perfil e pacote](sbom/A00-P230-CARGO-EVIDENCE-RECONCILIATION-2026-12-13.csv) — 912 associações, incluindo as três raízes.
- [Resumo e hashes de entrada/saída](sbom/A00-P230-CARGO-EVIDENCE-RECONCILIATION-SUMMARY-2026-12-13.json).
- [Código do gerador](../../tools/mesh-architecture/src/dependency_atlas.rs) e [despacho da CLI](../../tools/mesh-architecture/src/main.rs).

Exemplo para reproduzir a fotografia, da raiz do repositório:

```text
cargo run --locked --manifest-path tools/mesh-architecture/Cargo.toml -- atlas cargo-evidence docs/analysis/sbom 2026-12-13 \
  freenet-core@0.2.177=docs/analysis/sbom/A00-P217-FREENET-V0.2.177-LINUX-DEFAULT.cdx.json \
  fips-mesh@0.5.3=docs/analysis/sbom/A00-P218-FIPS-V0.5.3-LINUX-DEFAULT.cdx.json \
  libp2p@0.57.1-no-default-noise-quic=docs/analysis/sbom/A00-P218-RUST-LIBP2P-V0.57.1-LINUX-NO-DEFAULT-NOISE-QUIC.cdx.json \
  docs/analysis/sbom/A00-P219-REGISTRY-ARCHIVE-CHECKSUMS-2026-12-13.csv \
  docs/analysis/sbom/A00-P220-CRATE-LICENSE-ASSET-PATHS-2026-12-13.csv
```

## Resultado

| Perfil | Associações | Archives registry conferidos | Workspace | Raiz | Com caminho de licença | Com caminho de notice/atribuição | Sem caminho de licença ou notice |
|---|---:|---:|---:|---:|---:|---:|---:|
| FIPS `0.5.3` | 303 | 302 | 0 | 1 | 290 | 19 | 13 |
| Freenet `0.2.177` | 403 | 402 | 0 | 1 | 382 | 17 | 21 |
| rust-libp2p `0.57.1` Noise+QUIC | 206 | 195 | 10 | 1 | 188 | 5 | 18 |
| **Total** | **912** | **899** | **10** | **3** | **860** | **41** | **52** |

As categorias de licença e notice podem se sobrepor; “sem caminho” exige que ambos estejam vazios. O resumo registra os SHAs-256 dos três CycloneDX, dos CSVs P219/P220 e do CSV P230. Os hashes de entrada P219 e P220 são, respectivamente, `8aa0220f564c7fef3389d7dd2ee4a08ee6d4235365368817e546dfd17faa9f66` e `efdb4dd68ff2f5b67bed32600ebaa1242f71337a626c547d9bebcecd594f4fc9`.

## Verificações e limites

- `cargo fmt --manifest-path tools/mesh-architecture/Cargo.toml -- --check` — passou.
- `cargo run --locked ... atlas cargo-evidence ...` em `rust:1.100.1-slim` — compilou e gerou CSV e resumo JSON.
- Importação independente do CSV P230 no PowerShell e comparação campo a campo: zero divergências nos 909 registros P219 e 912 P220.
- Cobertura: cada purl/perfil do conjunto de SBOMs aparece exatamente uma vez em P220; cada componente não raiz aparece exatamente uma vez em P219.
- `cargo test` — não executado.

P230 automatiza hashes de archive e inventário de caminhos legais; não reproduz a normalização dos 335 repositórios upstream, os 643 commits VCS declarados em archives nem os `source_package_path` do P225. Esses campos seguem no atlas P225 como reconciliação de referência. Os caminhos detectados não determinam licença aplicável nem autorizam distribuição. Nenhum candidato foi executado; nenhuma dependência, nota ou seleção mudou; arquitetura e snapshots não foram alterados. Gate A00 permanece PENDENTE.

## Continuidade P231 — metadata VCS nos archives

P231 verifica os 650 archives localmente, confirma seus hashes P219 e compara `git.sha1`/`path_in_vcs` dos 643 `.cargo_vcs_info.json` com os valores P225. Esse cruzamento ainda não prova que os commits correspondem à árvore upstream; veja o [relatório P231](A00-P231-CARGO-ARCHIVE-SOURCE-PINS-2026-12-13.md).
