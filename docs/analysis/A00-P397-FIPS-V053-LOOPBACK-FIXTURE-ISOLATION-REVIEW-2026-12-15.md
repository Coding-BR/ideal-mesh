# A00 P397 — isolamento e retenção de estado no harness loopback FIPS

Data: 15/12/2026. Revisão estática da infraestrutura necessária à fixture P393, no source FIPS v0.5.3 pinado em `f4a5b4a8e61e340e6be7551608109a5c399f8353`. Nenhum teste, build ou tráfego foi executado.

## Entrega seletiva de pacotes

O harness permite reter pacotes na `TestNode.packet_rx`: testes existentes retiram `msg1` e `msg2` com `try_recv` e só passam ao handler a mensagem escolhida. A fixture P393 pode, portanto, simular perda de msg1 antes do handler e perda de msg2 depois da resposta sem modificar o transporte ou adicionar hooks de produção.

## Estado global do loopback

Os nodes de spanning-tree compartilham uma `LOOPBACK_REGISTRY` estática durante o processo. `make_test_node_with_config` insere nela um `UnboundedSender` por endereço; o contador global fornece endereços únicos. `cleanup_nodes` apenas chama `stop()` nos transports. O loopback tem `stop` no-op, e não há remoção desses endereços na rotina de cleanup inspecionada. Quando o receiver do node é descartado, a entrada antiga continua retendo o sender; um envio para ela falha por receiver fechado. Os endereços únicos evitam redirecionamento acidental para outro teste, mas não evitam crescimento do mapa/canais retidos.

Referências no pin: [registro e alocador de endereço global](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/spanning_tree.rs#L16-L30), [registro do node](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/spanning_tree.rs#L139-L163), [cleanup atual](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/spanning_tree.rs#L916-L923), [envio e canal fechado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/loopback.rs#L21-L35) · [send_async](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/loopback.rs#L93-L127) · [stop no-op](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/loopback.rs#L155-L164), [precedente de retirada manual de msg1/msg2](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/forged_initial_msg2.rs#L62-L81).

## Consequência para P393

A perda seletiva é viável sem intervenção no transporte: retirar `ReceivedPacket` da fila e descartá-lo, ou entregá-lo diretamente ao handler. A fixture deve chamar `cleanup_nodes`, mas não afirmar que isso desregistra endereços. Como o cenário cria quatro nodes uma vez e percorre burst, perdas, refill, retry e cutover nos mesmos quatro, o incremento é limitado a quatro entradas residuais por execução da fixture; não criar uma topologia nova a cada iteração. Se a cobertura exigir repetições da topologia no mesmo processo, será necessário preparar um registry com escopo de fixture ou cleanup explícito que também trate aliases.

Esse estado é do harness de testes, não do runtime do produto. A revisão não demonstra falha de roteamento entre testes: o alocador de endereço é global e monotônico no processo. Registra apenas retenção de recursos, relevante para testes repetidos ou suites extensas.

## Escopo e estado

Revisão documental do harness pinado; sem alteração upstream, dependências, arquitetura, notas ou seleção. Nenhum teste/build executado. P292-FIP-02, Gate A00 e P35 continuam pendentes.
