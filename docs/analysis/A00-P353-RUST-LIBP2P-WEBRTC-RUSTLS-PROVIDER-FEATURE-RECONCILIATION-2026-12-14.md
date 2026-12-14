# A00 P353 — reconciliação de providers Rustls em WebRTC native

Data da análise: 14/12/2026. **Leitura estática do commit upstream `7105dc9163976f9e748880f6b31a1c8e0bd3fa95`, lockfile e logs P352; nenhum build ou teste foi executado.**

## Objetivo

Explicar o panic Rustls registrado nos 23 resultados WebRTC Direct que falharam no job native do run 48765916100, sem misturá-lo com as três falhas QUIC v1 ou com o bloqueio de imagem de P350.

## Evidência de features

| Fonte | Configuração no pin observado |
| --- | --- |
| `interop-tests/Cargo.toml`, alvo nativo | Ativa `libp2p` com feature `tls` e `libp2p-webrtc` com feature `tokio`. |
| `transports/tls/Cargo.toml` | Rustls 0.23 com `default-features = false`; ativa `aws-lc-rs`, `prefer-post-quantum` e `std`. |
| `webrtc-rs/webrtc` v0.17.2, `dtls/Cargo.toml` | Rustls `>=0.23.27,<0.24`, sem features padrão; ativa `std` e `ring`. |
| `Cargo.lock` no commit `7105dc9` | Uma entrada Rustls 0.23.46 lista dependências `aws-lc-rs` e `ring`. |

O log do job registra em cenários WebRTC Direct a falha de seleção automática de `CryptoProvider`, com a instrução de instalar um provider padrão ou habilitar exatamente uma das features `aws-lc-rs` e `ring`. A stack trace passa por `rustls::webpki::server_verifier::WebPkiServerVerifier::builder`. O grafo de manifests e o lockfile explicam a mensagem: dois caminhos nativos unificam no mesmo Rustls e ativam providers distintos; um construtor DTLS que depende do provider automático não consegue escolher entre eles.

Essa é a explicação mais forte sustentada pelas fontes estáticas e combina com a separação observada no CSV: WebRTC Direct falha 23/23, enquanto 22/25 casos QUIC v1 passam. O registro não afirma uma causa para as três falhas QUIC.

## O que ainda precisa ser decidido

O ajuste de harness precisa escolher como WebRTC DTLS obtém seu provider em um processo que também usa o TLS libp2p com AWS-LC. Uma opção a avaliar é instalar explicitamente um provider padrão antes de abrir conexões DTLS, preservando o provider explícito já usado pelo transporte TLS; também é possível mudar a composição de features, se ambos os caminhos continuarem suportados. P353 não escolhe backend, não altera features e não demonstra compatibilidade de qualquer correção. A seleção exige revisão da política criptográfica/FIPS e do grafo exato de features.

## Consequência para A00

O achado melhora o diagnóstico do run posterior de `master`, mas não muda o resultado do candidato v0.57.1 do P292/P350, não valida Noise sobre QUIC e não aprova P35. Não converter a taxa do run hospedado em nota comparativa. P292-LIB-03 e Gate A00 permanecem pendentes.

## Fontes

- [Log native do run P352](https://github.com/libp2p/rust-libp2p/actions/runs/48765916100/job/149917750944) · [P352 — resultados e escopo](A00-P352-RUST-LIBP2P-POST-CANDIDATE-INTEROP-RESULTS-2026-12-14.md)
- [interop-tests/Cargo.toml no commit `7105dc9`](https://github.com/libp2p/rust-libp2p/blob/7105dc9163976f9e748880f6b31a1c8e0bd3fa95/interop-tests/Cargo.toml)
- [transports/tls/Cargo.toml no commit `7105dc9`](https://github.com/libp2p/rust-libp2p/blob/7105dc9163976f9e748880f6b31a1c8e0bd3fa95/transports/tls/Cargo.toml) · [Cargo.lock](https://github.com/libp2p/rust-libp2p/blob/7105dc9163976f9e748880f6b31a1c8e0bd3fa95/Cargo.lock)
- [webrtc-rs/webrtc v0.17.2 — dtls/Cargo.toml](https://github.com/webrtc-rs/webrtc/blob/v0.17.2/dtls/Cargo.toml)
- [P40 — rastreamento dos call paths criptográficos](A00-P40-RUST-LIBP2P-CRYPTO-CALLPATHS-2026-12-11.md) · [P35 — matriz de bancada](A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md)

## Limites

Conclusão estática a partir de manifests, lockfile e mensagem de runtime preservada no CI upstream. Não foram coletados `cargo tree -e features`, grafo de build ou reprodução isolada. Sem mudança no código, snapshot, arquitetura ou dependências do Ideal Mesh.
