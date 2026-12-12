# Registro de mudança — A00-P129

- **Data:** 12/12/2026
- **Arquivos:** relatório P129, README, changelog, índices de candidatos/matriz/etapa, ficha FIPS e readiness P23.
- **Mudança:** rastreia o caminho de erro de leitura conntrack até a contagem de sessões, expiração do pool e remoção NAT.
- **Por quê:** verificar se estado desconhecido do leitor é distinguido de um snapshot válido sem sessões.
- **Riscos/interfaces:** proc/netlink → snapshot do tick → pool → evento de remoção NAT. Erros viram zero sessões; falhas sustentadas além de TTL + grace podem interromper fluxo ativo. Efeito local condicional; sem reprodução.
- **Verificação:** leitura estática de `fips-gateway.rs`, `pool.rs`, `conntrack.rs`, configuração/documentação e testes-fonte. Sem build, testes, kernel, Netlink, firewall ou tráfego.
- **Critérios de aceite:** confirmar fallback de fonte, semântica de erro, transição temporal e limite dos testes relacionados; documentar recomendação sem alterar arquitetura.
- **Decisão:** modelar “desconhecido” separadamente de “zero sessões”, revisar fallback proc para Netlink e cobrir indisponibilidade sustentada em teste isolado. Nenhuma alteração de arquitetura ou snapshot.
