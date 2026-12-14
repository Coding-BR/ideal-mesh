# A00 P356 — reconciliação das árvores exatas de features Rustls

Data: 14/12/2026. **Árvores Cargo estáticas, offline e locked no candidato rust-libp2p v0.57.1; sem build, teste ou execução do candidato.**

## Objetivo e fonte

Reproduzir no SHA candidato `2fed78f074af91e0c7440eedd08b8f898ad4a3fe` as features resolvidas de Rustls no harness amplo `interop-tests` e no perfil de produto P25 `libp2p --no-default-features --features noise,quic`. Isso fecha a lacuna de feature-tree indicada por P353/P355 e separa o uso de Ring em Rustls do pacote Ring presente para outros caminhos.

O checkout temporário da tag `v0.57.1` corresponde ao SHA esperado e estava limpo. Ferramentas: Cargo 1.100.1, rustc 1.100.1; host Windows x86_64 e target selecionado `x86_64-unknown-linux-gnu`. Os dois comandos usaram `--locked --offline`; nenhum build script ou código de aplicação foi executado.

## Comandos reproduzidos

```text
cargo tree -p interop-tests --target x86_64-unknown-linux-gnu -e features -i rustls@0.23.45 --locked --offline
cargo tree -p libp2p --no-default-features --features noise,quic --target x86_64-unknown-linux-gnu -e features -i rustls@0.23.45 --locked --offline
```

Ambos terminaram com exit code 0. O primeiro cobre o grafo normal do pacote `interop-tests` para o target Linux, incluindo dependências de WebRTC e WebSocket; não representa testes executados. O segundo aplica diretamente o perfil de produto P25.

## Resultado por perfil

| Perfil | Features de Rustls 0.23.45 observadas | Origem relevante de provider |
| --- | --- | --- |
| `interop-tests`, target Linux | `aws-lc-rs`, `ring`, `std`, `tls12`, `prefer-post-quantum` | AWS-LC por `libp2p-tls` e também `reqwest`/`hyper-rustls`; Ring por `dtls → webrtc → libp2p-webrtc` e por `futures-rustls → libp2p-websocket`. |
| `libp2p`, sem defaults, `noise,quic`, target Linux | `aws-lc-rs`, `std`, `prefer-post-quantum` | AWS-LC por `libp2p-tls → libp2p-quic`; a feature `rustls/ring` não aparece nessa árvore. `ring` do pacote ainda pode existir por Noise/`quinn-proto`, fora da feature de provider Rustls. |

Isso confirma a ambiguidade de provider no grafo amplo do candidato e refina P355: **DTLS não é a única origem de `rustls/ring`; o WebSocket via `futures-rustls` também ativa a feature.** A call site DTLS observada em P355 continua sendo um usuário do provider automático relevante ao panic WebRTC de P352, mas a origem compartilhada da feature não pode ser descrita como exclusiva de DTLS. No perfil P25, por outro lado, a feature Rustls `ring` não está ativa: Ring aparece em outros ramos, enquanto TLS QUIC resolve Rustls com AWS-LC.

O resultado também significa que remover apenas WebRTC do harness não garante que `rustls/ring` desapareça: a rota `libp2p-websocket → futures-rustls` permanece no mesmo perfil amplo. Nenhuma opção de correção foi escolhida; qualquer alteração deve considerar todos os consumidores e a política cripto/FIPS.

## Efeito sobre A00 e limites

P356 substitui a incerteza de feature-tree de P355 por uma observação reproduzida e reforça que o achado de provider do P353 é de escopo do harness amplo, não do perfil mínimo P25. Isso continua sendo análise estática em target Linux coletado de host Windows: não é build Linux nativo, teste de interop, reprodução do panic nem avaliação de segurança. P350 continua registrando que os testes do candidato foram pulados; P352 é `master` posterior. P292-LIB-03, P35 e Gate A00 permanecem pendentes; sem nota, seleção ou adoção.

## Fontes

- [Candidato rust-libp2p v0.57.1](https://github.com/libp2p/rust-libp2p/tree/2fed78f074af91e0c7440eedd08b8f898ad4a3fe) · [manifest do harness](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/interop-tests/Cargo.toml) · [manifest TLS](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/tls/Cargo.toml) · [manifest WebSocket](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/websocket/Cargo.toml)
- [manifest WebRTC](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/webrtc/Cargo.toml) · [manifest DTLS webrtc-rs 0.17.2](https://github.com/webrtc-rs/webrtc/blob/v0.17.2/dtls/Cargo.toml) · [call site do builder DTLS](https://github.com/webrtc-rs/webrtc/blob/v0.17.2/dtls/src/conn/mod.rs#L2578-L2595)
- [P355 — escopo do achado](A00-P355-RUST-LIBP2P-CANDIDATE-WEBRTC-PROVIDER-SCOPE-2026-12-14.md) · [P353 — leitura anterior](A00-P353-RUST-LIBP2P-WEBRTC-RUSTLS-PROVIDER-FEATURE-RECONCILIATION-2026-12-14.md) · [P40 — caminhos de provider do perfil P25](A00-P40-RUST-LIBP2P-CRYPTO-CALLPATHS-2026-12-11.md)

## Próximas evidências

Uma correção exige política cripto/FIPS revisada e validação em bancada P35. Só depois executar interop exata do candidato, associar resultado ao SHA/lock e revisar as restantes lacunas da ficha; esta árvore de features não substitui esses gates.
