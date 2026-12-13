# A00 P201 — rechecagem da fila NAT no FIPS `master`

- **Objetivo e escopo:** revalidar no snapshot FIPS `master` `f89d36765d0e2acf028aea2e5a82481036c13052` a fila NAT de P128, que cobria v0.5.3.
- **Mudança:** criado o relatório [A00-P201](../analysis/A00-P201-FIPS-MASTER-NAT-QUEUE-RECHECK-2026-12-13.md), cobrindo canal de comandos, repasse dos eventos, limites atuais de query/pool e batching.
- **Efeito:** `NatDriver` continua com canal unbounded e producers sem backpressure downstream. O branch atual também limita queries concorrentes a 64, pool a burst 50/10 novas mappings por segundo e agrupa comandos pendentes num rebuild. Crescimento contínuo depende do throughput de lote, ainda não medido.
- **Limites:** leitura estática; sem build, testes, Netlink, tráfego ou medição de fila/memória. Nenhuma nota muda.
- **Arquivos/índices:** relatório P201, este registro, `CHANGELOG.md`, `docs/audit/ETAPA-00.md`, `docs/audit/MATRIZ.md`, `docs/audit/CANDIDATOS.md` e `docs/audit/FICHA-FIPS.md`.
- **Arquitetura:** sem mudança; ADRs e snapshots mantidos.
