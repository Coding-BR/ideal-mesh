# A00 P198 — revisão estática de hooks e chains NAT

- **Objetivo e escopo:** comparar os hooks/prioridades das base chains do FIPS `master` `f89d36765d0e2acf028aea2e5a82481036c13052` com a documentação nftables.
- **Mudança:** criado o relatório [A00-P198](../analysis/A00-P198-FIPS-MASTER-NAT-HOOK-CHAIN-SEMANTICS-REVIEW-2026-12-12.md), cobrindo chains NAT, raw/filter, composição das regras e política padrão.
- **Efeito:** não foi encontrada divergência de hook/prioridade no recorte. As chains de filtro sem política explícita usam `accept` por padrão; o conjunto de regras é seletivo e não constitui um firewall geral.
- **Limites:** leitura estática sem build/testes/kernel de laboratório, `nft list` ou tráfego. Outras chains, prioridades iguais, regras efetivas e forwarding do deployment não foram verificados.
- **Arquivos/índices:** relatório P198, este registro, `CHANGELOG.md`, `docs/audit/ETAPA-00.md`, `docs/audit/MATRIZ.md`, `docs/audit/CANDIDATOS.md` e `docs/audit/FICHA-FIPS.md`.
- **Arquitetura:** sem mudança; ADRs e snapshots mantidos.
