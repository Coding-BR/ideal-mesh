# A00 P355 — escopo do conflito Rustls no candidato rust-libp2p

Data da análise: 14/12/2026. **Reconciliação estática do candidato v0.57.1, manifests, lockfile, SBOM P218 e call site DTLS; nenhum teste ou build foi executado nesta análise.**

## Objetivo e critério

Determinar se o diagnóstico P353 do panic de `CryptoProvider` se aplica ao perfil mínimo P25 `--no-default-features --features noise,quic` ou ao harness nativo amplo de interoperabilidade. Separar evidência de pacote no SBOM de features efetivamente selecionadas e de comportamento em runtime.

## Candidato e harness amplo

No commit candidato `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`, o alvo nativo de `interop-tests` ativa `libp2p` com `tls` e `libp2p-webrtc` com `tokio`. No crate `libp2p-webrtc`, `tokio` ativa a dependência opcional `webrtc`; no crate `libp2p-tls`, Rustls 0.23 é configurado com `aws-lc-rs`, `prefer-post-quantum` e `std`. O lock do candidato resolve `webrtc`/`dtls` 0.17.2 e Rustls 0.23.45, cujo pacote resolvido lista `aws-lc-rs` e `ring`.

O `dtls` 0.17.2 seleciona Rustls sem defaults e pede `ring`/`std`. Seu construtor de verificador cliente usa `WebPkiServerVerifier::builder(...).build()` sem passar provider explícito. Portanto, a composição de features do **harness amplo** tem a mesma ambiguidade estática descrita em P353: `libp2p-tls` ativa AWS-LC enquanto DTLS ativa Ring para a mesma versão semver de Rustls. Isso explica plausivelmente o panic reportado em P352, mas não constitui execução do candidato v0.57.1.

## Perfil mínimo P25 e limite do SBOM

O SBOM Linux nativo P218 foi gerado para `libp2p@0.57.1`, sem defaults e com `noise,quic`. Sua lista contém 205 componentes e inclui `rustls@0.23.45`, `aws-lc-rs@1.18.1` e `ring@0.17.14`; não contém componentes `webrtc` ou `dtls`. O perfil P25, portanto, não contém no grafo normal/build coletado o caminho DTLS que chama o construtor automático de provider.

A presença do pacote `ring` no SBOM não significa que a feature `rustls/ring` foi ativada. P40 já localiza no perfil Noise+QUIC a seleção explícita de `aws_lc_rs::default_provider()` para as configurações TLS do QUIC e o uso separado de Ring em Noise e no HMAC do stateless reset. Assim, a ambiguidade WebRTC de P353 **não deve ser atribuída ao perfil mínimo P25** com base apenas no SBOM.

O limite do artefato permanece: P218 coleta dependências normal/build, não dev, e o formato do SBOM não registra o conjunto resolvido de features Rustls. Esta leitura não substitui `cargo tree -e features` para o harness, não prova quais alvos/branches foram compilados e não demonstra runtime. O teste de interop do candidato foi pulado por falha das imagens em P350; os resultados P352 são de `master` posterior.

## Consequência para A00

P355 restringe P353 ao harness amplo de interoperabilidade e deixa o perfil mínimo Noise+QUIC sem conflito DTLS demonstrado. Nenhum provider é escolhido e nenhuma feature/código é alterado. A decisão cripto/FIPS para compor TLS e WebRTC continua necessária antes de uma correção do harness.

Próxima evidência técnica: coletar uma árvore reproduzível de features para `interop-tests` no SHA candidato e executar essa suíte somente na bancada P35, após a política de provider receber revisão apropriada. P292-LIB-03, P35 e Gate A00 permanecem pendentes; sem nota ou adoção.

## Fontes

- [Manifest `interop-tests` no candidato](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/interop-tests/Cargo.toml) · [manifest `libp2p-tls`](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/tls/Cargo.toml) · [manifest `libp2p-webrtc`](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/transports/webrtc/Cargo.toml) · [lockfile candidato](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/Cargo.lock)
- [Manifest DTLS webrtc-rs 0.17.2](https://github.com/webrtc-rs/webrtc/blob/v0.17.2/dtls/Cargo.toml) · [construtor do verificador no DTLS](https://github.com/webrtc-rs/webrtc/blob/v0.17.2/dtls/src/conn/mod.rs#L2578-L2595)
- [P218 — SBOMs Linux nativos](A00-P218-NATIVE-LINUX-SBOMS-FIPS-LIBP2P-2026-12-13.md) · [SBOM rust-libp2p Noise+QUIC](sbom/A00-P218-RUST-LIBP2P-V0.57.1-LINUX-NO-DEFAULT-NOISE-QUIC.cdx.json) · [P40 — call paths cripto](A00-P40-RUST-LIBP2P-CRYPTO-CALLPATHS-2026-12-11.md)
- [P350 — testes pulados no candidato](A00-P350-RUST-LIBP2P-INTEROP-ACTION-PIN-RECONCILIATION-2026-12-14.md) · [P352 — CI upstream posterior](A00-P352-RUST-LIBP2P-POST-CANDIDATE-INTEROP-RESULTS-2026-12-14.md) · [P353 — diagnóstico no master](A00-P353-RUST-LIBP2P-WEBRTC-RUSTLS-PROVIDER-FEATURE-RECONCILIATION-2026-12-14.md)

## Limites

Leitura estática dos manifests e lockfile fixados, inventário P218 já validado e resultados upstream preservados em P350/P352. Não foi executado `cargo tree -e features`, build, teste, interop ou runtime local. Sem alteração de código, dependências, arquitetura, snapshot ou ADR.
