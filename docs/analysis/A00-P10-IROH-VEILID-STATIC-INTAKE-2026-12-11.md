# A00 P10 — triagem estática inicial de Iroh e Veilid

Data: 11/12/2026
Estado: fontes e perfis de manifesto fixados; revisão aprofundada, testes e comparação de interoperabilidade pendentes.

## Fontes auditadas

| Projeto | Tag consultada | Commit de código verificado | Pacotes no workspace `cargo metadata --no-deps` | Declaração nos pacotes do workspace |
|---|---|---|---:|---|
| Iroh | `v1.6.0` | `9432590936f1bb9b7ad6d3933d5584c0da1478fd` | 6 | todos `MIT OR Apache-2.0` |
| Veilid | `v0.5.8` | `759da70be95497cfaa2e0bb8c122b16c8cac449e` | 10 | todos `MPL-2.0` |

As fontes foram clonadas em diretórios temporários e não adicionadas ao Ideal Mesh. O manifest de Iroh define edition 2024 e MSRV 1.91 no crate `iroh`; seus defaults incluem métricas, fast Apple datapath, portmapper e TLS via `ring`. O manifest de Veilid define edition 2021 e Rust 1.89 na raiz do workspace; `veilid-core` usa Tokio por padrão e oferece seleções alternativas para async-std e WASM. `cargo metadata --no-deps --offline` mapeou os membros sem resolver ou baixar dependências. Os seis e dez registros de workspace incluem ferramentas/exemplos; não são contagem de componentes do runtime.

## Diferença de papel observada

Iroh se apresenta como camada de endpoints identificados por chave pública: tenta conexão direta com hole punching e pode recorrer a relays; o transporte QUIC usa `noq`. O workspace separa `iroh`, cliente/servidor de relay, tipos-base e crates DNS. O README do projeto informa que relays também podem ser operados por usuários. Isso o torna comparável ao papel de conectividade que o Ideal Mesh atribui a libp2p/FIPS, mas endpoints, descoberta, relay e controles operacionais ainda precisam ser mapeados requisito a requisito. [README no commit fixado](https://github.com/n0-computer/iroh/blob/9432590936f1bb9b7ad6d3933d5584c0da1478fd/README.md) · [Manifest do crate `iroh`](https://github.com/n0-computer/iroh/blob/9432590936f1bb9b7ad6d3933d5584c0da1478fd/iroh/Cargo.toml) · [Tag Veilid v0.5.8](https://gitlab.com/veilid/veilid/-/tags/v0.5.8)

Veilid se apresenta como uma rede/framework de aplicações P2P com DHT, RPC e rotas privadas, não apenas um transporte. Sua documentação lista UDP, TCP e WebSockets e descreve bootstrap por registro DNS TXT, que pode ser substituído, além de relays para nós com menor capacidade. O README do commit auditado também diz que VPSs com alta disponibilidade e recursos são cruciais para compor nós de suporte de roteamento. A diferença aponta para duas funções distintas — conectividade por endpoint em Iroh e serviços/roteamento de rede em Veilid — portanto eles não devem ser pontuados como substitutos diretos sem separar os requisitos. [Rede Veilid](https://veilid.com/documentation/networking/) · [Rotas privadas Veilid](https://veilid.com/documentation/private-routing/) · [README Veilid no commit fixado](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/README.md)

## Metadados e segurança preliminares

Iroh mantém no `Cargo.lock` `rustls 0.23.46`. O `cargo tree --locked --target x86_64-unknown-linux-gnu -p iroh@1.6.0 -e normal,build -i rustls@0.23.46` mostrou caminhos pelo `iroh`/`noq`, `iroh-relay`, `iroh-dns` e clientes HTTP. O release v1.6.0 registra atualização do Rustls para os advisories RUSTSEC-2026-0346 a 0349. Isto alinha o lockfile com a correção Rustls v0.23.46 já registrada em P3, mas não substitui uma revisão do grafo/features de distribuição do Ideal Mesh. [Release Iroh v1.6.0](https://github.com/n0-computer/iroh/releases/tag/v1.6.0)

Veilid mantém `rustls 0.23.43` no lockfile. No perfil padrão de `veilid-core`, `cargo tree` mostrou o caminho `veilid-core → futures-rustls → rustls` e as features `ring`, `logging` e `std`; `prefer-post-quantum` não apareceu nesse grafo. A versão é anterior a 0.23.46, mas, para o requisito específico analisado em P2/P3, o perfil consultado não demonstrou a feature de pré-condição. Isso não prova ausência de exposição em outros pacotes, features, configurações ou alvos e não é diagnóstico de vulnerabilidade.

No metadata dos manifests, Iroh declara MIT/Apache-2.0 e possui `LICENSE-MIT` e `LICENSE-APACHE` na raiz. Também há `iroh/LICENSE-BSD3` e `iroh-relay/LICENSE-BSD3`; P9 confirma que ambos entram nas listas dos crates correspondentes. O primeiro identifica partes derivadas de Tailscale em `./src/socket**`; o mapeamento completo para headers/arquivos não foi feito. Veilid declara MPL-2.0 nos dez pacotes e possui arquivo `LICENSE` na raiz e arquivos `LICENSE.md` em alguns pacotes; P9 confirma `LICENSE.md` nas listas de `veilid-core` e `veilid-server`.

## Limites e próximos passos

Não rodei builds, testes, benchmarks ou binários. `cargo tree` baixou metadados/fontes de dependências ao cache global do Cargo depois de a consulta offline falhar; nenhum código de dependência foi copiado para o Ideal Mesh. A revisão não analisou identidade/autorização em profundidade, armazenamento, roteamento malicioso, atualização segura, `unsafe`, FFI, licenças por arquivo, SBOM nem interoperabilidade. Os dados de documentação são declarações dos projetos, não resultados medidos.

Iroh e Veilid permanecem sem nota e sem aprovação; a matriz continua N/D. A escolha de papéis e o gate A00 continuam pendentes.
