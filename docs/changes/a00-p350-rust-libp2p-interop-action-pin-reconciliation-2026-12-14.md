# Registro de mudança — pin do plano de interop rust-libp2p (P350)

- **Data:** 14/12/2026.
- **Objetivo:** recuperar a revisão exata do test plan baixado pelo run público P300 e delimitar o que foi executado.
- **Resultado:** os logs dos jobs Chromium/native registram libp2p/test-plans em f5a4177001670e956befacc63c3fc97ab8d0a44e. Ambos falham antes dos testes ao construir imagens com parser/toolchain sem suporte a edition 2024; os dois passos de transporte foram pulados. A fonte/JSONs dessa revisão implicam 216 specs nativos esperados, reconstruídos estaticamente (10 self-pairs, 206 entre IDs); nenhum foi executado.
- **Consequência:** P292-LIB-03 permanece aberto. Para futura execução, fixar o commit externo e Node, atualizar a imagem Cargo, registrar pares/resultados e manter QUIC v1 separado de Noise/TCP ou WebSocket. P35 e Gate A00 continuam pendentes.
- **Fontes:** [relatório P350](../analysis/A00-P350-RUST-LIBP2P-INTEROP-ACTION-PIN-RECONCILIATION-2026-12-14.md), [P300](../analysis/A00-P300-RUST-LIBP2P-NOISE-QUIC-INTEROP-COVERAGE-2026-12-14.md), [P292](../analysis/A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md), [logs Chromium](https://github.com/libp2p/rust-libp2p/actions/runs/38812671667/job/116689512311), [logs native](https://github.com/libp2p/rust-libp2p/actions/runs/38812671667/job/116689512614).
- **Verificações:** inspeção read-only dos logs de Actions, workflow, action.yml, gerador TypeScript e inputs JSON fixados. A contagem foi derivada estaticamente; nenhum gerador, npm, container, build ou teste foi executado.
- **Arquitetura:** sem mudança; nenhum código, dependência, snapshot ou ADR alterado. Gate A00 permanece pendente.
