# Registro de mudança — A00-P136

- **Data:** 12/12/2026
- **Arquivos:** relatório P136, README, changelog, índices de candidatos/matriz/etapa, ficha FIPS e readiness P23.
- **Mudança:** segue panic após início do worker NAT até o shutdown do gateway e verifica que o teste-fonte existente não cobre cleanup explícito.
- **Por quê:** completar o caminho de lifecycle deixado fora do escopo de P135 e separar falha de spawn de panic em worker ativo.
- **Riscos/interfaces:** panic em NatTable::apply sob unwind encerra o worker; shutdown não envia Stop ao receiver descartado e não chama cleanup explícito. Gatilho real e estado do kernel não confirmados.
- **Verificação:** leitura estática do worker, driver, gateway, exclusão NAT e teste-fonte; consulta da documentação Rust sobre unwind. Sem build, teste, serviço, kernel, Netlink, firewall ou tráfego.
- **Critérios de aceite:** confirmar a ordem do panic, notificação do gateway, resultado do shutdown, chamada de cleanup e limite do teste existente.
- **Decisão:** tratar panic no worker com cleanup explícito e ampliar o teste para afirmar a limpeza. Nenhuma alteração de arquitetura ou snapshot.
