# A00 P357 — rechecagem Linux isolada da árvore Rustls

Data: 14/12/2026. **Reprodução estática das árvores P356 em container Linux com rede desativada e entradas somente leitura; nenhum build, teste ou código do candidato foi executado.**

## Objetivo e ambiente

Repetir os dois comandos de P356 com host do Cargo e target `x86_64-unknown-linux-gnu` Linux, mantendo o checkout v0.57.1 e o cache Cargo sem escrita. Isso valida a seleção de target/host da observação de features, não executa a bancada de testes P35.

- Pin de fonte: `libp2p/rust-libp2p` v0.57.1, SHA `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`; checkout temporário limpo.
- Imagem local oficial `rust:1.100.1-slim`, fixada por digest `sha256:391b75c3f92c9be38199a8c5b93a4e05394f1b33e288aac99f327706f918a578` (`rust@sha256:391b75c3f92c9be38199a8c5b93a4e05394f1b33e288aac99f327706f918a578`). Cargo `1.100.1 (3acc79c0c 2026-11-05)` e rustc `1.100.1 (20ddd0171 2026-11-25)` foram consultados dentro da imagem.
- Docker Desktop 29.6.2; o host físico é Windows, enquanto o processo Cargo dentro do container é Linux e usa o target Linux.
- `docker run --rm --network none --read-only --user 1000:1000 --cap-drop ALL --security-opt no-new-privileges --pids-limit 128 --memory 1g --cpus 2`; `/tmp` foi tmpfs com `noexec,nosuid` e limite de 64 MiB. Checkout e `C:\Users\adria\.cargo` foram montados somente leitura; `CARGO_HOME=/cargo`, `CARGO_NET_OFFLINE=true`.

## Comandos e resultados

Os comandos abaixo foram executados no container, com exit code 0:

```text
cargo tree -p interop-tests --target x86_64-unknown-linux-gnu -e features -i rustls@0.23.45 --locked --offline
cargo tree -p libp2p --no-default-features --features noise,quic --target x86_64-unknown-linux-gnu -e features -i rustls@0.23.45 --locked --offline
```

As árvores reproduzem P356. O harness `interop-tests` ativa `rustls/aws-lc-rs` e `rustls/ring`: AWS-LC aparece por `libp2p-tls` e `reqwest`/`hyper-rustls`; Ring aparece por `dtls → webrtc → libp2p-webrtc` e por `futures-rustls → libp2p-websocket`. No perfil P25 Noise+QUIC, Rustls ativa AWS-LC, `std` e `prefer-post-quantum`, sem feature `rustls/ring`; `quinn-proto/ring` permanece como feature de outro pacote.

## Limites e efeito sobre A00

P357 elimina a diferença de host/target Windows→Linux para estas árvores estáticas. Cargo apenas leu manifests, lock e metadata local, sem compilar ou executar build scripts. `--network none` restringe este container; não demonstra política efetiva de egress do host e não constitui aceite integral do laboratório P35. Nenhum teste positivo/negativo, build candidato, peer ou runtime foi executado. P292-LIB-03, P35, revisão cripto/FIPS e Gate A00 continuam pendentes; sem escolha de provider, nota ou adoção.

Esta coleta não altera P356: ambos os relatórios mantêm suas condições de host explícitas e se complementam. Nenhum código, dependência, snapshot, ADR ou fronteira de confiança mudou.

## Referências

- [P356 — árvores no host Windows](A00-P356-RUST-LIBP2P-EXACT-FEATURE-TREE-RECONCILIATION-2026-12-14.md) · [P355 — escopo DTLS](A00-P355-RUST-LIBP2P-CANDIDATE-WEBRTC-PROVIDER-SCOPE-2026-12-14.md)
- [P292-LIB-03](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md) · [P35 — matriz host/alvo e bancada](A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md)
- [Fonte do candidato](https://github.com/libp2p/rust-libp2p/tree/2fed78f074af91e0c7440eedd08b8f898ad4a3fe) · [manifest `interop-tests`](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/interop-tests/Cargo.toml) · [manifest WebSocket](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/websocket/Cargo.toml)
