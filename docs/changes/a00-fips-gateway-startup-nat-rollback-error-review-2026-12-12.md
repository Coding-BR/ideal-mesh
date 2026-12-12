# Registro de mudança — A00-P134

- **Data:** 12/12/2026
- **Arquivos:** relatório P134, README, changelog, índices de candidatos/matriz/etapa, ficha FIPS e readiness P23.
- **Mudança:** registra que dois caminhos de falha no startup tentam limpar a tabela NAT, mas descartam o resultado.
- **Por quê:** verificar se a falha primária preserva evidência de sucesso ou falha do rollback do estado privilegiado.
- **Riscos/interfaces:** erro em port-forwards/rota → cleanup direto da tabela → exit 1; remoção não confirmada se cleanup retorna erro. Estado residual não observado.
- **Verificação:** leitura estática de `fips-gateway.rs` e `nat.rs`, buscas nos testes-fonte e exame do snapshot/documentação do projeto. Sem build, testes, Netlink, serviço, firewall ou tráfego.
- **Critérios de aceite:** confirmar os branches, o tipo de retorno, tratamento do resultado, testes localizados e separar o caminho do startup do shutdown via worker.
- **Decisão:** reportar separadamente erro primário e rollback; cobrir ambos os branches com cleanup fake. Nenhuma alteração de arquitetura ou snapshot.
