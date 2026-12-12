# A00 P175 — revisão de backpressure de eventos de conexão

- **Data:** 12/12/2026
- **Objetivo:** revisar o PR Freenet #6786 na v0.2.177.
- **Escopo:** `peer_connection_listener`, entrega de eventos, filas de saída por peer, ordem, encerramento e contabilização de comandos descartados; fonte `725d894a545d5c80abed12f53253413d800f336f`.
- **Resultado:** `hand_over_conn_event` mantém uma única reserva enquanto drena comandos de saída em ordem; eventos de entrada, primeiro frame nativo e fechamento usam o mesmo caminho. A análise estática não encontrou reordenação nem dupla contagem nas rotas revisadas.
- **Limites:** envio de transporte lento bloqueia a espera pela reserva e por novos comandos; `conn.recv()` não é consultado durante o hand-over, pausando ACK/reenvio. Filas têm capacidade limitada (1.024 eventos globais e 128 comandos por peer), sem medição de memória/latência agregada sob congestionamento.
- **Verificação:** leitura estática do código e dos 16 testes-fonte adicionados; nada foi executado. O PR declara fmt/clippy, 716 testes de `network_bridge`, 30 repetições e 23 checks no merge; não reproduzidos aqui. Tag sem assinatura verificável.
- **Decisão:** nenhuma nota/dependência muda; matriz N/D e Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** [A00-P175-FREENET-CONNECTION-EVENT-BACKPRESSURE-REVIEW-2026-12-12.md](../analysis/A00-P175-FREENET-CONNECTION-EVENT-BACKPRESSURE-REVIEW-2026-12-12.md).