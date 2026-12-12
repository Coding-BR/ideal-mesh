# Registro de mudança — A00-P122

- **Data:** 12/12/2026
- **Arquivos:** relatório P122 e índices/estado das fichas A00.
- **Mudança:** revisa ownership, falha no cleanup e persistência entre reinícios da rota local do pool no gateway Linux.
- **Por quê:** completar o exame estático do ciclo de recursos privilegiados do gateway depois do cleanup proxy NDP P121.
- **Riscos/interfaces:** erro ao remover a rota zera `route_added`; no próximo start, “File exists” é aceito sem validar/assumir a rota. Uma rota local residual pode entregar tráfego do pool à pilha local se a tabela NAT for removida; acesso a serviço depende do firewall e não foi demonstrado.
- **Verificação:** leitura estática do FIPS SHA `f4a5b4a8e61e340e6be7551608109a5c399f8353`, da ordem NAT/rota, da semântica em `ip-route(8)` e das fontes de teste. Sem build, testes, execução de `ip`/`nft`, inspeção de rotas ou tráfego.
- **Critérios de aceite:** rastrear criação, cleanup e próximo start; separar potencial entrega local de acesso efetivo a serviço; registrar limites de runtime.
- **Decisão:** preservar pendência de cleanup após erro e validar a rota preexistente segundo política explícita de ownership/reconciliação. Sem alteração de fonte upstream, arquitetura ou snapshots.
