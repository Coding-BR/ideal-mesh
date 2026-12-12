# A00 P96 — métricas de recursos na telemetria Freenet

- Revisado estaticamente o evento `resource_utilization` do reporter principal no commit Freenet `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`.
- Registrados campos de memória/CPU, tráfego acumulado, caminhos QUIC e contadores agregados de falha de leitura/escrita de segredos; a amostra usa `peer_id` do nó, ocorre no primeiro ciclo de lote e depois aproximadamente a cada minuto.
- Delimitado o achado: campos agregados não incluem conteúdo de segredo nem identificador de delegate, mas revelam pressão de recurso e sinais de integridade/armazenamento por nó. Acesso e retenção do coletor não verificados.
- Atualizados ficha Freenet, candidatos, ETAPA-00, prontidão A00, README e changelog. Sem mudança de nota, arquitetura ou dependência.
- Sem builds, testes ou tráfego de rede.
