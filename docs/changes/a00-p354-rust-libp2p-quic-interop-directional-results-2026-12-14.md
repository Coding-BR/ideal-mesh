# Registro de mudança — direção dos resultados QUIC v1 (P354)

- **Data:** 14/12/2026.
- **Objetivo:** verificar a orientação dos três casos QUIC v1 falhos no run P352 usando a ordem definida pelo gerador fixado.
- **Resultado:** native como dialer falha contra Python, JVM e C; os mesmos pares passam com Python/JVM/C como dialers e native como listener. O harness usa o mesmo `SwarmBuilder::with_quic()` para ambos os papéis; `is_dialer` escolhe `dial()` ou `listen_on()`. A assimetria está confirmada, mas a extremidade causadora não foi isolada.
- **Fontes:** [relatório P354](../analysis/A00-P354-RUST-LIBP2P-QUIC-INTEROP-DIRECTIONAL-RESULTS-2026-12-14.md), job native P352 e gerador no SHA `12e2ff4`.
- **Verificações:** leitura do `results.csv`, `generator.ts` e do harness nativo. Nenhum teste ou build executado.
- **Arquitetura:** sem mudança; P292-LIB-03, P35 e Gate A00 permanecem pendentes.
