# Registro de mudança — A00-P138

- **Data:** 12/12/2026
- **Arquivos:** relatório P138, README, changelog, índices de candidatos/matriz/etapa, ficha FIPS e readiness P23.
- **Mudança:** cruza TUN, Ethernet, BLE, NAT, conntrack, rota, sockets, chave persistente e logs com identidades/capabilities do pacote Linux.
- **Por quê:** atender ao próximo passo de P137 antes de recomendar uma conta de serviço ou bounding set.
- **Riscos/interfaces:** /run/fips root:fips 0750 e sockets agrupados; key file 0600 em /etc/fips; requisitos de rede variam por transporte e serviço. Estado efetivo e compatibilidade não-root não testados.
- **Verificação:** leitura estática de código, unidades, instalador e guia; consulta às páginas Linux capabilities/chmod/chown. Sem unit, capabilities, daemon, build ou testes.
- **Critérios de aceite:** identificar operações privilegiadas e condicionais, dependências de arquivos e sockets e limitações para um perfil não-root.
- **Decisão:** preparar matriz de privilégio/ownership por serviço e transporte em laboratório antes de fixar capabilities. Nenhuma alteração de arquitetura ou snapshot.
