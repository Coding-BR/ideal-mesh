# A00 P202 — rechecagem de recursos do conntrack no FIPS `master`

- **Objetivo e escopo:** reavaliar P130 no snapshot FIPS `master` `f89d36765d0e2acf028aea2e5a82481036c13052`, distinguindo memória de snapshots e volume de entrada percorrido.
- **Mudança:** criado o relatório [A00-P202](../analysis/A00-P202-FIPS-MASTER-CONNTRACK-SNAPSHOT-RESOURCE-RECHECK-2026-12-13.md), cobrindo probe de startup e leituras proc/Netlink escopadas.
- **Efeito:** o probe materializa snapshot sem prefixo e o descarta após identificar a fonte; nos ticks o escopo não impõe teto numérico de entradas, proc ainda lê o arquivo inteiro e Netlink percorre o dump IPv6 completo.
- **Limites:** leitura estática; sem build, testes, kernel, tráfego ou medição de heap/CPU. Sem OOM ou impacto operacional demonstrado; nenhuma nota muda.
- **Arquivos/índices:** relatório P202, este registro, `CHANGELOG.md`, `docs/audit/ETAPA-00.md`, `docs/audit/MATRIZ.md`, `docs/audit/CANDIDATOS.md` e `docs/audit/FICHA-FIPS.md`.
- **Arquitetura:** sem alteração; ADRs e snapshots mantidos.
