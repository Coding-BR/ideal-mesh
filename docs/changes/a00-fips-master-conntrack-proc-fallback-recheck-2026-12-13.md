# A00 P203 — rechecagem do fallback conntrack no FIPS `master`

- **Objetivo e escopo:** revalidar no FIPS `master` `f89d36765d0e2acf028aea2e5a82481036c13052` o fallback proc/Netlink e os efeitos de P129.
- **Mudança:** criado o relatório [A00-P203](../analysis/A00-P203-FIPS-MASTER-CONNTRACK-PROC-FALLBACK-RECHECK-2026-12-13.md), cobrindo escolha da fonte, erro do snapshot, tick e startup.
- **Efeito:** Netlink só é tentado com `NotFound`; outros erros proc viram snapshot vazio nos ticks. Isso pode deixar de renovar sessão e reclaim mapping após TTL + grace sob falha sustentada sem consulta DNS renovadora.
- **Limites:** leitura estática; teste-fonte consultado, não executado. Sem syscalls, Netlink real, kernel, build, testes ou tráfego. Política é documentada como intencional; sem novo defeito confirmado ou mudança de nota.
- **Arquivos/índices:** relatório P203, este registro, `CHANGELOG.md`, `docs/audit/ETAPA-00.md`, `docs/audit/MATRIZ.md`, `docs/audit/CANDIDATOS.md` e `docs/audit/FICHA-FIPS.md`.
- **Arquitetura:** sem alteração; ADRs e snapshots mantidos.
