# A00 P352 — resultados de interop posteriores ao candidato rust-libp2p

Data da análise: 14/12/2026. **Leitura read-only do upstream `master` e do Actions run 48765916100; nenhum build ou teste foi executado nesta análise.**

## Escopo e identidade da fonte

O run `Interoperability Testing` 48765916100 foi iniciado por `push` no commit `7105dc9163976f9e748880f6b31a1c8e0bd3fa95` de `master` (11/12/2026). Esse commit não é o candidato v0.57.1 do P350 (`2fed78f...`). O workflow ainda referencia `libp2p/test-plans@master`; os logs desta execução registram que o conteúdo baixado estava no SHA `12e2ff491db21115b8e775e0eb7ee51056d203fb`.

## Imagens e execução observadas

| Job | Imagem no commit `7105dc9` | Resultado do run |
| --- | --- | --- |
| Native, 149917750944 | `cargo-chef:0.1.72-rust-1.89.0-bullseye` | A imagem construiu. O passo de testes executou e falhou. O `results.csv` dos logs contém 48 pares: QUIC v1 teve 22/25 sucessos; WebRTC Direct teve 0/23 sucessos. |
| Chromium, 149917751571 | `rust:1.89` e `cargo-chef` v0.1.78 | A imagem construiu e o passo de testes passou. O `results.csv` contém 10 pares, todos com sucesso: 7 WebRTC Direct e 3 WebTransport. |

O workspace desse commit declara Rust 1.89.0 e Edition 2024. Assim, esse run é evidência de que as imagens posteriores conseguiram preparar o workspace Edition 2024; ele não reproduz os arquivos/imagens do candidato v0.57.1 de P350.

## Falhas native

Os 23 resultados WebRTC Direct falharam. Os logs repetem o panic do Rustls: não foi possível determinar automaticamente um `CryptoProvider` de processo; a mensagem pede `CryptoProvider::install_default()` ou que exatamente uma das features `aws-lc-rs` e `ring` esteja habilitada. A associação com os resultados WebRTC Direct é observada no run; a causa deve ser confirmada pela leitura do grafo de features e do caminho de inicialização nesse commit.

Três pares QUIC v1 falharam: candidate↔Python v0.x, candidate↔JVM v1.3 e candidate↔C v0.0.1. Os outros 22 pares QUIC v1 passaram. P352 registra os resultados, mas não atribui uma causa às três falhas. QUIC v1 permanece um transporte standalone nessa matriz e não demonstra Noise sobre QUIC.

O job separado de hole-punch também falhou. Não é substituto para os jobs de interop de transporte.

## Consequência para A00

P352 fecha o bloqueio de preparação de imagem apenas como evidência posterior do `master`: os dois builders geraram imagens e Chromium completou o job. O native ainda falha no conjunto de resultados descrito acima. Nenhum desses resultados é do SHA v0.57.1 usado no perfil candidato de P292, e o run público hospedado não satisfaz por si só o laboratório isolado de P35.

Próximas questões técnicas: rastrear o provider Rustls habilitado e sua inicialização para WebRTC Direct; classificar separadamente os três pares QUIC v1 com falha; e, depois dos gates de laboratório, obter resultados para o pin candidato e o perfil de interesse. O run usa `test-plans@master` e tags de imagem sem digest publicado neste registro; para recibo reproduzível, fixar ambos por commit/digest. P292-LIB-03, P35 e Gate A00 permanecem pendentes.

## Fontes

- [Commit upstream `7105dc9`](https://github.com/libp2p/rust-libp2p/commit/7105dc9163976f9e748880f6b31a1c8e0bd3fa95) · [run 48765916100](https://github.com/libp2p/rust-libp2p/actions/runs/48765916100)
- [Job native 149917750944](https://github.com/libp2p/rust-libp2p/actions/runs/48765916100/job/149917750944) · [job Chromium 149917751571](https://github.com/libp2p/rust-libp2p/actions/runs/48765916100/job/149917751571)
- [Dockerfile native no commit](https://github.com/libp2p/rust-libp2p/blob/7105dc9163976f9e748880f6b31a1c8e0bd3fa95/interop-tests/Dockerfile.native) · [Dockerfile Chromium no commit](https://github.com/libp2p/rust-libp2p/blob/7105dc9163976f9e748880f6b31a1c8e0bd3fa95/interop-tests/Dockerfile.chromium)
- [Workflow de interop no commit](https://github.com/libp2p/rust-libp2p/blob/7105dc9163976f9e748880f6b31a1c8e0bd3fa95/.github/workflows/interop-test.yml) · [workspace Cargo.toml](https://github.com/libp2p/rust-libp2p/blob/7105dc9163976f9e748880f6b31a1c8e0bd3fa95/Cargo.toml)
- [Ação de transporte test-plans no SHA observado](https://github.com/libp2p/test-plans/blob/12e2ff491db21115b8e775e0eb7ee51056d203fb/.github/actions/run-transport-interop-test/action.yml)
- [P350 — revisão do pin v0.57.1](A00-P350-RUST-LIBP2P-INTEROP-ACTION-PIN-RECONCILIATION-2026-12-14.md) · [P351 — causa das falhas de imagem](A00-P351-RUST-LIBP2P-INTEROP-EDITION-2024-IMAGE-FAILURE-ROOT-CAUSE-2026-12-14.md)

## Limites

Revisão de arquivos e logs existentes, sem reprodução local. Os resultados refletem outro commit do upstream, um plano de testes obtido por referência móvel e o ambiente CI público; não são nota, aprovação, benchmark, auditoria independente ou prova de isolamento. Sem mudança de arquitetura, código ou dependências do Ideal Mesh.

A reconciliação estática das features que explicam o panic Rustls em WebRTC Direct está no [P353](A00-P353-RUST-LIBP2P-WEBRTC-RUSTLS-PROVIDER-FEATURE-RECONCILIATION-2026-12-14.md); a seleção de backend continua pendente de revisão. A direção das três falhas QUIC foi delimitada no [P354](A00-P354-RUST-LIBP2P-QUIC-INTEROP-DIRECTIONAL-RESULTS-2026-12-14.md): falham com native como dialer e passam no sentido inverso, sem causa isolada.
