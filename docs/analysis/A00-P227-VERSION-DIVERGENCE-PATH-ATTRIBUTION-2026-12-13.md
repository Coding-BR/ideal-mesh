# A00 P227 — caminhos das divergências de versão

Data: 13/12/2026.

## Objetivo e método

P227 parte das divergências por família registradas em P226 e acrescenta rotas de dependência até os purls observados nos três perfis Linux. O cálculo usa busca em largura sobre as arestas direcionadas parent→dependency de P225 e guarda uma rota mínima de exemplo por purl/perfil. Foram conferidos os 21 saltos registrados contra as arestas de origem: todos existem, com distâncias entre uma e cinco arestas. São 11 dependências diretas na raiz e dez transitivas; a distribuição por perfil é FIPS 5, Freenet 9 e rust-libp2p 7.

Os três sources foram inspecionados nos commits fixados por P217/P218, sem checkout ou alteração do upstream:

| Perfil | Commit de source |
|---|---|
| FIPS `v0.5.3` | `f4a5b4a8e61e340e6be7551608109a5c399f8353` |
| Freenet `v0.2.177` | `725d894a545d5c80abed12f53253413d800f336f` |
| rust-libp2p `v0.57.1`, Noise+QUIC sem defaults | `2fed78f074af91e0c7440eedd08b8f898ad4a3fe` |

## O que os caminhos esclarecem

- **FIPS:** `clap@4.6.6`, `sha2@0.11.0`, `tokio@1.53.1` e `zeroize@1.9.0` são diretos no manifest raiz. `rustls@0.23.46` chega pelo caminho de cinco arestas `fips-mesh → nostr-sdk → nostr-relay-pool → async-wsocket → tokio-rustls → rustls`. [Manifest no commit auditado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/Cargo.toml#L50-L68).
- **Freenet:** `clap`, `curve25519-dalek@4.1.3`, `ed25519-dalek@2.2.0`, `rustls@0.23.46`, `sha2@0.11.3`, `tokio@1.53.1` e `zeroize@1.9.2` aparecem como diretos na raiz do pacote. O alias `curve25519-dalek-v4` é a dependência de runtime em `4.1.3`; o código QUIC importa esse alias. Já a declaração sem alias `curve25519-dalek = "5.0.0"` fica em `[dev-dependencies]`, portanto é excluída do grafo P225. A versão normal/build `5.1.0` observada no grafo chega por `x25519-dalek@3.0.0`, não pela declaração de teste. `sha2@0.10.9` tem, como rota mínima, `freenet → ed25519-dalek@2.2.0 → sha2@0.10.9`. [Manifest raiz](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/Cargo.toml#L124-L217), [declaração de teste](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/Cargo.toml#L329-L330) e [uso do alias em QUIC](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/transport/quic/identity.rs#L150-L203).
- **rust-libp2p:** as sete rotas do recorte são transitivas na raiz da facade. `tokio@1.53.2` chega por `libp2p-quic → quinn`; `rustls@0.23.45`, por `libp2p-quic → libp2p-tls`; `sha2@0.10.9`, por `libp2p-noise → snow`; `sha2@0.11.0`, `ed25519-dalek@3.0.0`, `curve25519-dalek@5.0.0` e `zeroize@1.9.1` têm rotas via `libp2p-identity`. A declaração `tokio` no manifest raiz está em `[dev-dependencies]`; o purl selecionado no perfil aparece no grafo normal/build através de Quinn. [Manifest da facade](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/libp2p/Cargo.toml#L76-L141), [manifest QUIC](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/quic/Cargo.toml#L15-L28) e [manifest TLS](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/tls/Cargo.toml#L20-L30).

## Artefatos e limites

O [CSV de rotas mínimas](sbom/A00-P227-VERSION-DIVERGENCE-SHORTEST-PATHS-2026-12-13.csv) mantém perfil, purls raiz/alvo, commit source, relação com a raiz, distância, primeiro salto e uma rota legível. O [resumo JSON](sbom/A00-P227-VERSION-DIVERGENCE-PATH-SUMMARY-2026-12-13.json) registra contagens, fontes, método e limites.

Uma rota mínima é apenas um caminho encontrado; pode haver outras rotas. A presença no grafo normal/build não prova ativação de feature, inclusão no binário, alcançabilidade de símbolos ou uso em runtime. O relatório não resolve unificação de features, requisitos criptográficos nem compatibilidade. Não foi executado código candidato, build, teste, benchmark ou runtime. Nenhuma dependência, nota, ADR, arquitetura ou seleção mudou; o Gate A00 permanece PENDENTE.
