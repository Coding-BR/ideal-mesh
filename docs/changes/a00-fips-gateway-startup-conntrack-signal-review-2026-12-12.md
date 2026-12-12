# Registro de mudança — A00-P132

- **Data:** 12/12/2026
- **Arquivos:** relatório P132, README, changelog, índices de candidatos/matriz/etapa, ficha FIPS e readiness P23.
- **Mudança:** rastreia parada recebida durante leituras conntrack iniciais, após criação de NAT/rota e antes do loop de sinais.
- **Por quê:** verificar se o prazo de stop do serviço inclui toda a fase que já alterou estado do kernel.
- **Riscos/interfaces:** sinal pendente → probe + até três snapshots → estado inicial → loop principal → cleanup. Atraso depende da tabela e não foi medido; possível estado residual sob kill externo, não observado.
- **Verificação:** leitura estática de `fips-gateway.rs`, `nat.rs`, `net.rs`, leitores conntrack e unidades de serviço. Sem build, testes, serviço, kernel, Netlink, firewall ou tráfego.
- **Critérios de aceite:** confirmar ordem de criação/cleanup, número de snapshots antes da seleção de sinal e prazos declarados dos pacotes.
- **Decisão:** avaliar tratamento de sinal e cleanup durante startup, com leitor bloqueável em teste isolado. Nenhuma alteração de arquitetura ou snapshot.
