# Registro de mudança — controle manual de ticks na fixture multi-peer (P403)

- **Data:** 15/12/2026.
- **Objetivo:** confirmar que a agenda de retries P399 pode ser conduzida sem ticks de rekey concorrentes.
- **Mudança:** registrar que `run_tree_test_with_configs` devolve nós dirigidos manualmente, não inicia o loop RX e processa filas por passes controláveis; atualizar P393/P399 e o critério P292-FIP-02.
- **Evidência:** leitura estática do harness e do `run_rx_loop` no pin FIPS v0.5.3.
- **Limites:** nenhum teste/build/tráfego; seam, observador e fixture multi-peer ainda pendentes.
- **Arquitetura:** sem mudança; nenhum snapshot atualizado.
