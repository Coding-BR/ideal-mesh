# Registro de mudança — A00-P133

- **Data:** 12/12/2026
- **Arquivos:** relatório P133, README, changelog, índices de candidatos/matriz/etapa, ficha FIPS e readiness P23.
- **Mudança:** documenta a fase serial de remoção proxy NDP e rota anterior ao pedido de cleanup NAT.
- **Por quê:** verificar se o timeout NAT de 10 s cobre toda a sequência final do gateway.
- **Riscos/interfaces:** shutdown → subprocessos `ip` em série → rota → Stop NAT. Sem deadline local/total na fase de rede; impacto depende do tempo agregado e do prazo externo restante, não medidos.
- **Verificação:** leitura estática de `net.rs`, `fips-gateway.rs`, `pool.rs`, `nat.rs` e limites declarados nas unidades de serviço. Sem build, testes, serviço, subprocesso, kernel, firewall ou tráfego.
- **Critérios de aceite:** confirmar ordem, awaits, limites e escopo do timeout do NAT; distinguir o recorte das esperas anteriores e da confirmação NAT.
- **Decisão:** definir política de deadline global e cobertura com executor de comandos fake. Nenhuma alteração de arquitetura ou snapshot.
