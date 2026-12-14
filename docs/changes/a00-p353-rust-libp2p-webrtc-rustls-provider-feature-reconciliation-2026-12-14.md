# Registro de mudança — providers Rustls no interop WebRTC native (P353)

- **Data:** 14/12/2026.
- **Objetivo:** cruzar o panic Rustls do run P352 com as features dos manifests e o lockfile do mesmo SHA upstream.
- **Resultado:** `libp2p-tls` ativa `aws-lc-rs`; DTLS de `webrtc` v0.17.2 ativa `ring`; o lock reúne os dois em Rustls 0.23.46. Isso explica a falha de seleção automática observada em WebRTC Direct, mas requer confirmação por grafo resolvido e reprodução controlada.
- **Decisão:** nenhuma escolha de provider ou backend feita. Avaliar inicialização explícita e composição de features conforme a política criptográfica/FIPS.
- **Fontes:** [relatório P353](../analysis/A00-P353-RUST-LIBP2P-WEBRTC-RUSTLS-PROVIDER-FEATURE-RECONCILIATION-2026-12-14.md), [P352](../analysis/A00-P352-RUST-LIBP2P-POST-CANDIDATE-INTEROP-RESULTS-2026-12-14.md).
- **Verificações:** leitura estática de manifests, lockfile e log existente. Nenhum `cargo tree`, build ou teste executado.
- **Arquitetura:** sem mudança; P292-LIB-03, P35 e Gate A00 permanecem pendentes.
