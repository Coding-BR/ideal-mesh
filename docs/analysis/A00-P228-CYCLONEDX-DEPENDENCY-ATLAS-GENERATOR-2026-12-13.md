# A00 P228 — gerador Rust do atlas CycloneDX

Data: 13/12/2026. Estado: camada-base reproduzível; enriquecimentos P225 continuam separados.

## Escopo

P228 acrescenta o subcomando `atlas cargo` à ferramenta Rust `mesh-architecture` ([módulo](../../tools/mesh-architecture/src/dependency_atlas.rs), [CLI](../../tools/mesh-architecture/src/main.rs)). Ele lê SBOMs CycloneDX 1.6 fornecidos explicitamente, valida purls, referências e arestas, agrega componentes por purl e gera CSVs de nós, arestas e URLs VCS, além de um resumo JSON com hashes dos arquivos de entrada. O comando não consulta a rede nem executa código dos candidatos e não adiciona dependências Cargo.

Exemplo usado para esta fotografia, na raiz do repositório:

```text
cargo run --locked --manifest-path tools/mesh-architecture/Cargo.toml -- atlas cargo docs/analysis/sbom 2026-12-13 \
  freenet-core@0.2.177=docs/analysis/sbom/A00-P217-FREENET-V0.2.177-LINUX-DEFAULT.cdx.json \
  fips-mesh@0.5.3=docs/analysis/sbom/A00-P218-FIPS-V0.5.3-LINUX-DEFAULT.cdx.json \
  libp2p@0.57.1-no-default-noise-quic=docs/analysis/sbom/A00-P218-RUST-LIBP2P-V0.57.1-LINUX-NO-DEFAULT-NOISE-QUIC.cdx.json
```

## Resultado

A ferramenta gerou os [nós](sbom/A00-P228-CYCLONEDX-DEPENDENCY-NODES-2026-12-13.csv), [arestas](sbom/A00-P228-CYCLONEDX-DEPENDENCY-EDGES-2026-12-13.csv), [URLs VCS](sbom/A00-P228-CYCLONEDX-UPSTREAM-REPOSITORIES-2026-12-13.csv) e [resumo](sbom/A00-P228-CYCLONEDX-DEPENDENCY-SUMMARY-2026-12-13.json). São 660 purls de componentes, três raízes, 909 associações componente/perfil e 2.365 arestas (146 diretas e 2.219 transitivas). O conjunto perfil/origem/destino/tipo de aresta coincide com P225 em 2.365/2.365 linhas; os 663 purls e a associação direta/transitiva por perfil também coincidem.

O CSV base contém 353 URLs VCS literais de CycloneDX. P225 agrupa 335 raízes de repositório após normalização e reconciliação; P228 não reduz endereços com subdiretórios, sufixo `.git` ou barra final a uma raiz presumida. Há três associações componente/perfil sem URL VCS no CycloneDX; a tabela P225 usa reconciliação/inferência para esses casos. A diferença documenta escopo e evita tratar URL declarada como identidade de repositório verificada.

## Verificações e limites

- `cargo fmt --manifest-path tools/mesh-architecture/Cargo.toml -- --check` — passou.
- `cargo run --locked ... atlas cargo ...` em `rust:1.100.1-slim` — compilou e gerou as quatro saídas acima.
- Comparação de dados P228↔P225 — 2.365/2.365 arestas iguais e zero divergências de perfil ou dependência direta.
- `cargo test` — não executado.

O `cargo check` nativo Windows foi bloqueado ao compilar dependências pela ausência de `link.exe`; a compilação e geração foram concluídas no contêiner Linux da toolchain pinada. P228 é uma camada-base lida dos SBOMs, não recria os campos enriquecidos de source pin, pacote/source path, license paths ou reconciliação de P219/P220 no P225. A visualização SVG foi acrescentada em continuidade P229. Esses limites estão no resumo gerado. Nenhuma arquitetura, snapshot, dependência de produção, nota ou seleção mudou; Gate A00 permanece PENDENTE. [Relatório P229](A00-P229-DEPENDENCY-GRAPH-SVG-2026-12-13.md).
