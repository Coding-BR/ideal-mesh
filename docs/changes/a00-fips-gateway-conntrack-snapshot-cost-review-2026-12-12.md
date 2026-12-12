# Registro de mudança — A00-P130

- **Data:** 12/12/2026
- **Arquivos:** relatório P130, README, changelog, índices de candidatos/matriz/etapa, ficha FIPS e readiness P23.
- **Mudança:** rastreia volume e custo da leitura periódica de conntrack pelos caminhos proc e Netlink.
- **Por quê:** verificar se o teto de mappings do gateway também limita o trabalho de ler sessões do namespace.
- **Riscos/interfaces:** leitor completo da tabela → snapshot → tick do pool. CPU e memória temporária crescem com as entradas/destinos lidos; efeito e escala dependem do limite externo do kernel e não foram medidos.
- **Verificação:** leitura estática de `pool.rs`, `conntrack.rs`, `fips-gateway.rs` e testes-fonte do parser. Sem build, testes, benchmark, kernel, Netlink, firewall ou tráfego.
- **Critérios de aceite:** confirmar frequência, filtros, estruturas temporárias, orçamento, thread que aguarda e cobertura existente; separar custo potencial de indisponibilidade observada.
- **Decisão:** avaliar filtro pelo prefixo/endereço do pool e orçamento explícito para volume/duração; medir alta cardinalidade em laboratório antes de qualquer decisão. Nenhuma alteração de arquitetura ou snapshot.
