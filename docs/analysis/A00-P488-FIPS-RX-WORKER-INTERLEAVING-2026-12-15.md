# A00 P488 — intercalamento RX e worker FMP

## Ordem observada

O [RX no pin](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/rx_loop.rs#L223-L313) usa seleção com prioridade ao fallback. Durante o lote de pacotes, intercala a drenagem a cada 32 pacotes com orçamento de 32 resultados e faz uma drenagem final de até 256. O processamento de cada pacote é aguardado com await no mesmo loop. O worker pode enviar um resultado enquanto o handler está em andamento.

O caminho de [reinício ou substituição](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/handshake.rs#L1075-L1360) executa a retirada do peer antigo, a autorização e a alocação, seguidas do envio e da promoção. Há condições de autenticação, ociosidade e limitação de reinício. A promoção pode ocorrer no tratamento de um único msg1 aceito.

## Sequência a verificar

1. O RX despacha um job FMP antigo ao [worker](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/decrypt_worker.rs). O job precede as mensagens posteriores de registro e retirada na fila do mesmo shard.
2. Sem fallback pronto no ponto de seleção, o RX inicia o tratamento de um msg1 de reinício aceito. O handler retira o peer e pode receber o mesmo índice numérico na nova sessão.
3. O worker conclui o job antigo antes ou depois da promoção, enquanto o RX permanece no handler. O resultado fica no canal até o RX voltar a consumi-lo.
4. A comparação descrita em [P487](A00-P487-FIPS-WORKER-SESSION-LIFETIME-2026-12-15.md) deve ser avaliada após a conclusão do handler. O ensaio deve observar efeitos no peer e no dispatch, além do resultado de descarte.

A prioridade do RX limita a janela de intercalamento. Uma fila já pronta na seleção é atendida primeiro. A sequência exige que o job esteja em voo quando o processamento do pacote começa, ou que a drenagem deixe resultados pendentes durante o lote.

## Limites

O [driver](../../tools/mesh-lab-observe/tests/fixtures/fmp_worker_epoch.rs) representa as duas ordens de conclusão e impede consumo durante o handler. Os testes são sintéticos. Não demonstram que o reinício, a reutilização ou qualquer efeito ocorrem no candidato em execução. P35 e A00 continuam pendentes.
