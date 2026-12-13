# A00 P195 — dump conntrack interrompido no FIPS `master`

- **Objetivo e escopo:** verificar como o leitor Netlink do FIPS `master` `f89d36765d0e2acf028aea2e5a82481036c13052` trata `NLM_F_DUMP_INTR` e como o snapshot alimenta o pool.
- **Mudança:** criado o relatório [A00-P195](../analysis/A00-P195-FIPS-MASTER-CONNTRACK-DUMP-INTERRUPTION-REVIEW-2026-12-12.md), comparando `count_dump`, a atualização dos mappings e a documentação do kernel.
- **Efeito:** `count_dump` aceita `NLMSG_DONE` sem testar `NLM_F_DUMP_INTR`, e o comentário declara que dumps marcados como interrompidos são aceitos. Se entradas ativas forem omitidas em amostras ao longo de TTL + grace, o pool pode deixar de protegê-las. Condicional; sem ocorrência ou efeito em runtime observados.
- **Limites:** caminho Netlink do gateway Linux; sem build, testes, Miri, syscall ou tráfego. P148 segue ligado ao release FIPS `v0.5.3`; nenhuma nota ou decisão de adoção muda.
- **Arquivos/índices:** relatório P195, este registro, `CHANGELOG.md`, `docs/audit/ETAPA-00.md`, `docs/audit/MATRIZ.md`, `docs/audit/CANDIDATOS.md` e `docs/audit/FICHA-FIPS.md`.
- **Arquitetura:** sem mudança; ADRs e snapshots mantidos.
