# A00 P403 — controle manual de ticks na fixture multi-peer FMP

Data: 15/12/2026. Revisão estática do harness Node no pin FIPS v0.5.3 `f4a5b4a8e61e340e6be7551608109a5c399f8353`, para validar se o cronograma P399 pode dirigir `check_rekey` sem ticks concorrentes. Nenhum teste, build ou tráfego foi executado.

## Evidência do harness

`run_tree_test_with_configs` cria cada `TestNode` com `make_test_node_with_config`, que constrói um `Node`, registra o transporte loopback e devolve o receptor de pacotes. O helper não inicia `Node::run_rx_loop` nem chama `Node::start`. A convergência é conduzida por `initiate_handshake` e pelos helpers que drenam filas.

`process_available_packets` processa diretamente os pacotes já enfileirados e chama `handle_msg1`, `handle_msg2` ou `handle_encrypted_frame`. Ele captura o tamanho de cada fila no começo do passe; um pacote enviado durante o passe fica para o seguinte. Assim, a fixture pode reter, descartar ou entregar cada pacote e dirigir a ordem dos handlers sem um dispatcher de produção rodando em paralelo.

O tick periódico está no `run_rx_loop`: seu intervalo chama `check_rekey` junto das outras tarefas de lifecycle. Como o helper da árvore não inicia esse loop, os nós de teste não disparam esse tick automaticamente. Os testes existentes chamam `check_rekey` diretamente quando desejam cutover ou iniciar rekey.

Referências no pin: [construção de TestNode](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/spanning_tree.rs#L108-L180), [processamento manual de pacotes](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/spanning_tree.rs#L339-L380), [árvore com configuração por Node](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/spanning_tree.rs#L836-L850), [loop de recepção e tick](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/rx_loop.rs#L48-L75), [chamada periódica de check_rekey](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/rx_loop.rs#L478-L482), [chamadas diretas de check_rekey em testes](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/rekey_parity.rs#L129-L168).

## Efeito na agenda P399

A agenda T0–T4 pode continuar sendo conduzida manualmente: chamar `check_rekey` nos spokes depois do backdate; reter e encaminhar pacotes pela fila do hub; e avançar separadamente o relógio do bucket e `now_ms` dos retries. Para preservar essa propriedade, a futura fixture deve usar os helpers `TestNode`/`run_tree_test_with_configs` e não iniciar `Node::start` ou `run_rx_loop`.

O snapshot da fila por passe também exige que a fixture modele cada salto como passe separado quando um pacote produzido num handler precisa ser inspecionado antes da entrega seguinte. Isso mantém a cadência de um salto por passe que o helper estabelece.

P403 elimina a dúvida sobre interferência de ticks automáticos no harness, mas não prova o resultado do limiter ou do protocolo. Continuam pendentes a seam test-only do `HandshakeRateLimiter`, o observador de decisões, a fixture multi-peer executada, P292-FIP-02, Gate A00 e P35. Sem mudança de código, dependências, notas, seleção, ADR, arquitetura ou snapshot. [P396 — seam do relógio/observador](A00-P396-FIPS-V053-TEST-CLOCK-OBSERVER-COMPATIBILITY-2026-12-15.md) · [P399 — agenda T0–T4](A00-P399-FIPS-V053-FMP-RETRY-SPACING-TRACE-2026-12-15.md) · [P402 — precondições de idade](A00-P402-FIPS-V053-MULTIPEER-FIXTURE-PRECONDITION-CONSOLIDATION-2026-12-15.md).
