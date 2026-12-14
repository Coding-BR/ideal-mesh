# A00 P354 — assimetria direcional nos resultados QUIC v1

Data da análise: 14/12/2026. **Releitura read-only do `results.csv`, do gerador fixado e do harness nativo no SHA P352; nenhum teste foi executado nesta análise.**

## Escopo e semântica dos nomes

O run 48765916100 registra 25 pares QUIC v1 no job native, dos quais 22 passaram e três falharam. O gerador baixado nesse run está no commit `12e2ff491db21115b8e775e0eb7ee51056d203fb`; em `transport-interop/src/generator.ts`, o nome do caso é `${id1} x ${id2}` e `id1` é o `dialerID`, enquanto `id2` é o `listenerID`.

## Pares com resultado assimétrico

| Dialer → listener | Resultado | Sentido inverso |
| --- | --- | --- |
| `native-rust-libp2p-head` → `python-v0.x` | Falha | Python → native: sucesso |
| `native-rust-libp2p-head` → `jvm-v1.3` | Falha | JVM → native: sucesso |
| `native-rust-libp2p-head` → `c-v0.0.1` | Falha | C → native: sucesso |

Assim, os três pares falhos não são falhas simétricas entre as mesmas implementações: cada combinação passa quando o peer externo inicia e o native escuta. O resultado delimita a falha à orientação native-como-dialer em conjunto com esses listeners; sozinho, não distingue defeito no dialer native de incompatibilidade no listener remoto ou da interação entre ambos. Os logs de processos paralelos não foram usados para atribuir erro de timeout a um caso individual.

No harness native (`interop-tests/src/lib.rs` e `arch.rs`), `build_swarm` é chamado antes do ramo por papel e usa a mesma construção `SwarmBuilder::with_quic()` para os dois sentidos. `is_dialer` seleciona depois `swarm.dial()` ou `swarm.listen_on()`; não escolhe um builder, provider ou configuração QUIC diferente. Portanto, a assimetria observada não é explicada por uma ramificação de configuração QUIC no harness. Isso ainda não identifica se a causa está no caminho de saída, no listener remoto ou na interação entre eles.

## Consequência e limite

Esta evidência estreita a investigação de P352 para o estabelecimento QUIC v1 no sentido outbound do native, mas não fornece causa raiz nem altera os 22/25 resultados. QUIC v1 continua standalone e não é Noise sobre QUIC. O run pertence a `master` posterior, não ao pin candidato v0.57.1, e não satisfaz P35. P292-LIB-03 e Gate A00 seguem pendentes.

## Fontes

- [Run 48765916100 — job native e CSV](https://github.com/libp2p/rust-libp2p/actions/runs/48765916100/job/149917750944)
- [Gerador no SHA `12e2ff4`](https://github.com/libp2p/test-plans/blob/12e2ff491db21115b8e775e0eb7ee51056d203fb/transport-interop/src/generator.ts)
- [Runner de interop no commit `7105dc9`](https://github.com/libp2p/rust-libp2p/blob/7105dc9163976f9e748880f6b31a1c8e0bd3fa95/interop-tests/src/lib.rs) · [builder nativo](https://github.com/libp2p/rust-libp2p/blob/7105dc9163976f9e748880f6b31a1c8e0bd3fa95/interop-tests/src/arch.rs)
- [P352 — resultados upstream posteriores](A00-P352-RUST-LIBP2P-POST-CANDIDATE-INTEROP-RESULTS-2026-12-14.md) · [P353 — features/provider Rustls](A00-P353-RUST-LIBP2P-WEBRTC-RUSTLS-PROVIDER-FEATURE-RECONCILIATION-2026-12-14.md)

## Limites

Leitura de resultados e fonte do gerador, sem reprodução, captura de pacotes ou inspeção dos peers externos. Nenhuma atribuição de vulnerabilidade ou falha criptográfica. Sem mudança de código, dependências ou arquitetura do Ideal Mesh.
