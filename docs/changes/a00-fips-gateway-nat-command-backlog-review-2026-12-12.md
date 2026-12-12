# Registro de mudança — A00-P128

- **Data:** 12/12/2026
- **Arquivos:** relatório P128, README, changelog, índices de candidatos/matriz/etapa e ficha FIPS.
- **Mudança:** rastreia a fila unbounded de comandos NatDriver e a interação com rebuilds e Stop.
- **Por quê:** verificar se o rate limit do pool também limita o trabalho ainda pendente no worker.
- **Riscos/interfaces:** producer usa `crossbeam_channel::unbounded`; o worker drena em `Vec` e faz rebuild que pode aguardar o kernel por segundos. Crescimento e atraso são condicionais; não medidos. Stop usa a mesma fila e pode contribuir para P127.
- **Verificação:** leitura estática de `nat.rs`, `pool.rs`, `dns.rs`, `fips-gateway.rs` e teste-fonte de batching. Sem build, teste, Netlink, daemon ou tráfego.
- **Critérios de aceite:** confirmar ausência de teto, localizar produtores e consumidores, separar limite de mappings vivos de backlog pendente e preservar a qualificação condicional.
- **Decisão:** medir throughput e avaliar limite/coalescência com ordem de eventos preservada; nenhuma alteração arquitetural ou em snapshots.
