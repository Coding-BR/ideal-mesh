# A00 P205 — rechecagem da replay window 32-bit no FIPS `master`

- **Objetivo e escopo:** revalidar no branch `master` `f89d36765d0e2acf028aea2e5a82481036c13052` o narrowing registrado em P82–P84 e rastrear counters recebidos nos perfis FMP/FSP atuais.
- **Mudança:** criado o relatório [A00-P205](../analysis/A00-P205-FIPS-MASTER-REPLAY-WINDOW-32BIT-RECHECK-2026-12-13.md), comparando a aritmética da janela, os headers, o decrypt worker, o rekey e os targets ARM32 declarados.
- **Efeito:** `diff`/`shift` ainda são convertidos para `usize` antes da comparação com 8192. Em 32-bit, um counter alto pode fazer uma diferença antiga truncar para uma posição livre e permitir uma segunda aceitação após AEAD. Limites do rekey controlam envio e não impõem teto ao receive.
- **Limites:** leitura estática; sem build ARM32, testes, job CI, pacote ou tráfego. Requer frame válido e chave de sessão; não demonstra falsificação de AEAD sem chave.
- **Arquivos/índices:** relatório P205, este registro, `CHANGELOG.md`, `docs/audit/ETAPA-00.md`, `docs/audit/MATRIZ.md`, `docs/audit/CANDIDATOS.md` e `docs/audit/FICHA-FIPS.md`.
- **Arquitetura:** sem alteração; ADRs e snapshots mantidos.
