# Registro de mudança — A00-P135

- **Data:** 12/12/2026
- **Arquivos:** relatório P135, README, changelog, índices de candidatos/matriz/etapa, ficha FIPS e readiness P23.
- **Mudança:** rastreia a falha de criação do worker NAT até a tentativa final de cleanup e identifica que Stop/tabela não são alcançados.
- **Por quê:** verificar o tratamento dos recursos privilegiados quando a thread que os possui não inicia.
- **Riscos/interfaces:** erro local de `Builder::spawn` após tabela e rota → closure descartada → receiver de Stop fechado → nenhuma chamada explícita à exclusão NAT. Estado residual não observado.
- **Verificação:** leitura estática do gateway, `NatDriver`, cleanup, teste-fonte de drop, Cargo.lock e fonte Rust `Builder::spawn`. Sem build, testes, serviço, kernel, Netlink, firewall ou tráfego.
- **Critérios de aceite:** confirmar ordem, posse da tabela, resultado do spawn, detecção pelo gateway e alcance do cleanup; separar de falha dentro de worker ativo.
- **Decisão:** preservar um caminho de cleanup quando spawn falha e testar com injeção de erro e `NatTable` fake. Nenhuma alteração de arquitetura ou snapshot.
