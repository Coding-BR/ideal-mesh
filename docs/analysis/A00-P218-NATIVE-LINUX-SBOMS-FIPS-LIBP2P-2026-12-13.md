# A00 P218 — SBOMs nativos Linux de FIPS e rust-libp2p

Data: 13/12/2026.

## Objetivo e fontes fixadas

Completar a atualização dos três perfis primários P25 para host e alvo Linux nativos, usando o gerador versionado em P217. Os clones upstream foram obtidos diretamente das tags fixadas e permaneceram limpos:

| Projeto | Tag/commit verificado | Manifesto | Perfil |
|---|---|---|---|
| FIPS | `v0.5.3` / `f4a5b4a8e61e340e6be7551608109a5c399f8353` | `Cargo.toml` na raiz | `fips-mesh@0.5.3`, defaults |
| rust-libp2p | `v0.57.1` / `2fed78f074af91e0c7440eedd08b8f898ad4a3fe` | `libp2p/Cargo.toml` | `libp2p@0.57.1`, sem defaults, `noise,quic` |

Ambas as coletas usaram Rust/Cargo 1.100.1 em host/alvo `x86_64-unknown-linux-gnu`. Os comandos consultaram somente metadados e a árvore Cargo, com `--offline --locked`; não houve build nem execução dos candidatos.

## Resultados

| Perfil | Nós incluindo raiz | Arestas `normal,build` | Diretas | SHA-256 LF de `Cargo.lock` | SHA-256 do SBOM |
|---|---:|---:|---:|---|---|
| FIPS `v0.5.3`, defaults | 303 | 700 | 40 | `70b1e2a25c3d626f9b4c006ab46456075f1ffdde0c2fd1a7529752aaf21e5b8a` | `302af27605ab56772852d3ed9d7e629b37832d0bc410e70e56fca4449b4fa2fd` |
| rust-libp2p `v0.57.1`, sem defaults, Noise+QUIC | 206 | 496 | 14 | `2c76e9db134bcb20c0529f59ec40d03f0d54c2f50bf23678099fb7461c0d33a5` | `2003c05f41b3247aafb53463b745de9f62c0c575b96abd0526d0ff187e35ac6b` |

Artefatos versionados:

- [FIPS — Linux defaults](sbom/A00-P218-FIPS-V0.5.3-LINUX-DEFAULT.cdx.json)
- [rust-libp2p — Linux sem defaults, Noise + QUIC](sbom/A00-P218-RUST-LIBP2P-V0.57.1-LINUX-NO-DEFAULT-NOISE-QUIC.cdx.json)

## Comparação com P25

Os totais antigos representam os mesmos alvos Linux coletados em host Windows. Para FIPS, P25 tinha 304 nós e 700 arestas; o grafo Linux nativo tem 303 nós e as mesmas 700 arestas. `windows-link@0.2.1` desaparece, e a aresta de `libloading@0.8.9` muda de `windows-link` para `cfg-if@1.0.4`. As 40 dependências diretas permanecem iguais.

Para rust-libp2p, P25 tinha 205 nós, 494 arestas e 14 dependências diretas; o perfil Linux nativo tem 206, 496 e 14. O pacote adicional é `pkg-config@0.3.33`. A mudança de arestas inclui `aws-lc-sys -> pkg-config`, `cc -> libc` e `jobserver -> libc`; a aresta antiga `jobserver -> getrandom` não aparece no perfil Linux.

As identidades de pacote foram comparadas por nome/versão, pois P25 usava refs UUID e P218 usa purls estáveis. Não houve diferença nas declarações de licença Cargo dos componentes compartilhados. Essa igualdade compara apenas strings de manifest; não verifica arquivos de licença, notices, conteúdo de archives `.crate` ou compatibilidade jurídica.

P25 permanece versionado como evidência histórica Windows→Linux. Os artefatos P218 complementam P217 e não sobrescrevem snapshots antigos. O hash de lockfile é SHA-256 após normalizar CRLF para LF, para que a representação seja independente do checkout.

## Verificações e limites

- `cargo fmt --all -- --check` e `cargo check --locked --workspace` foram executados com a ferramenta P217; ambos passaram. Nenhum código da ferramenta mudou em P218.
- CycloneDX CLI 0.33.1 validou os dois documentos com `--input-version v1_6 --fail-on-errors`.
- Clone/commit e perfil foram fixados; o gerador verifica limpeza, identidade do pacote, resolução pelo lockfile e refs internas.
- Nenhum `cargo test`, build, benchmark ou runtime de FIPS/rust-libp2p foi executado.

Este trabalho cobre só os commits/release e perfis da tabela. Branches atuais, outros targets/features, archives publicados, inventário legal completo, desempenho e interoperabilidade continuam pendentes. Não muda pontuação, seleção ou arquitetura; Gate A00 permanece PENDENTE.
