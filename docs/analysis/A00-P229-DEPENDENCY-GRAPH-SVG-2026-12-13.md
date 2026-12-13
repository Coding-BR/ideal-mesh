# A00 P229 — visualização SVG dos grafos Cargo

Data: 13/12/2026. Estado: três visualizações estáticas geradas a partir dos SBOMs CycloneDX P217/P218.

## Escopo e método

P229 acrescenta `atlas cargo-svg` à ferramenta Rust `mesh-architecture` ([módulo](../../tools/mesh-architecture/src/dependency_atlas.rs), [CLI](../../tools/mesh-architecture/src/main.rs)). O comando lê os mesmos três CycloneDX 1.6 fixados e produz um SVG autocontido por perfil. Uma busca em largura calcula a menor distância em arestas desde a raiz para posicionar os componentes em camadas. As arestas diretas da raiz são destacadas em verde; arestas transitivas são cinza. Forma e cor distinguem raiz, crates locais de workspace e pacotes de registry. Cada nó inclui purl e URL VCS declarada em tooltip; o cabeçalho preserva commit source e SHA-256 do SBOM de entrada.

Os arquivos não usam scripts ou recursos externos. A saída pode ser gerada pela sintaxe:

```text
cargo run --locked --manifest-path tools/mesh-architecture/Cargo.toml -- atlas cargo-svg docs/analysis/sbom 2026-12-13 \
  freenet-core@0.2.177=docs/analysis/sbom/A00-P217-FREENET-V0.2.177-LINUX-DEFAULT.cdx.json \
  fips-mesh@0.5.3=docs/analysis/sbom/A00-P218-FIPS-V0.5.3-LINUX-DEFAULT.cdx.json \
  libp2p@0.57.1-no-default-noise-quic=docs/analysis/sbom/A00-P218-RUST-LIBP2P-V0.57.1-LINUX-NO-DEFAULT-NOISE-QUIC.cdx.json
```

## Arquivos e contagens

- [FIPS `0.5.3`](sbom/A00-P229-DEPENDENCY-GRAPH-fips-mesh-0-5-3-2026-12-13.svg) — 303 nós incluindo a raiz, 700 arestas.
- [Freenet `0.2.177`](sbom/A00-P229-DEPENDENCY-GRAPH-freenet-core-0-2-177-2026-12-13.svg) — 403 nós incluindo a raiz, 1.169 arestas.
- [rust-libp2p `0.57.1`, Noise+QUIC sem defaults](sbom/A00-P229-DEPENDENCY-GRAPH-libp2p-0-57-1-no-default-noise-quic-2026-12-13.svg) — 206 nós incluindo a raiz, 496 arestas.

As contagens coincidem com os três SBOMs usados por P228 e preservam o escopo de arestas Cargo `normal,build`. Os cabeçalhos registram estas entradas:

| Perfil | Commit source | SHA-256 do SBOM |
|---|---|---|
| FIPS `0.5.3` | `f4a5b4a8e61e340e6be7551608109a5c399f8353` | `302af27605ab56772852d3ed9d7e629b37832d0bc410e70e56fca4449b4fa2fd` |
| Freenet `0.2.177` | `725d894a545d5c80abed12f53253413d800f336f` | `36a11871226a8a1b446ddf0006036e7410bce81569c670726a23ffc04ce3ff5e` |
| rust-libp2p `0.57.1` | `2fed78f074af91e0c7440eedd08b8f898ad4a3fe` | `2003c05f41b3247aafb53463b745de9f62c0c575b96abd0526d0ff187e35ac6b` |

## Verificações e limites

- `cargo fmt --manifest-path tools/mesh-architecture/Cargo.toml -- --check` — passou.
- `cargo run --locked ... atlas cargo-svg ...` em `rust:1.100.1-slim` — compilou e gerou os três SVGs.
- Os arquivos foram abertos com parser XML e renderizados no Chrome; a contagem de nós/arestas confere com os grafos de entrada.
- `cargo test` — não executado.

A projeção reflete somente as relações registradas no SBOM; presença no grafo não prova ativação de feature, inclusão no binário, alcançabilidade de símbolos ou uso em runtime. A visualização não recompõe o enriquecimento de source pins, repositórios normalizados e caminhos de licenças P219/P220 no atlas P225; essa camada continua separada. Layout amplo pode exigir rolagem horizontal e vertical para inspecionar todos os nós. Não houve execução dos candidatos, seleção de dependência, atribuição de nota ou mudança de arquitetura/snapshot. Gate A00 permanece PENDENTE.
