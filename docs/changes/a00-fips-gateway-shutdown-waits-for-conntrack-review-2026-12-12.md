# Registro de mudança — A00-P131

- **Data:** 12/12/2026
- **Arquivos:** relatório P131, README, changelog, índices de candidatos/matriz/etapa, ficha FIPS e readiness P23.
- **Mudança:** rastreia o watch de parada do tick até a espera de task e a sequência do cleanup.
- **Por quê:** verificar se timeout do cleanup NAT cobre também trabalho aguardado antes de sua chamada.
- **Riscos/interfaces:** sinal → branch atual do tick → join da task → gravação final → cleanup de rede/NAT. O leitor pode não ter prazo total; atraso acima do service manager depende da tabela e não foi medido.
- **Verificação:** leitura estática de `fips-gateway.rs`, `pool.rs`, `conntrack.rs` e achados P126/P127/P130. Sem build, testes, daemon, kernel, Netlink, service manager ou tráfego.
- **Critérios de aceite:** confirmar ordem de seleção/await, inexistência de timeout no join, operação que pode aguardar e limpeza que fica após ela.
- **Decisão:** avaliar cancelamento/timeout que preserve a distinção entre snapshot incompleto e vazio; cobrir sinal durante leitura lenta com teste isolado. Nenhuma alteração de arquitetura ou snapshot.
