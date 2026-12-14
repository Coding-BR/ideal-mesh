# Registro de mudança — rechecagem dos PRs Relay rust-libp2p (P282)

- **Data:** 14/12/2026.
- **Objetivo e aceite:** atualizar P266 com status dos PRs, reviews e check-runs dos heads atuais e confirmar se a mudança chegou ao `master` ou ao release auditado.
- **Escopo/interfaces:** refs públicos de `master`/`v0.57.1`, fonte Relay fixada, metadados, comparação, reviews e check-runs de #6365/#6849.
- **Resultado:** os dois PRs permanecem abertos e sem aprovação; `master` e `v0.57.1` mantêm os pins de P266 e o limite integrado `>` por peer. A API de Actions continua listando #6849 com CI/interop `action_required` e Semantic PR `startup_failure`; #6365 só lista Semantic PR success. Os check-runs resumidos não incluem testes concluídos.
- **Arquivos:** relatório P282; `README.md`; `CHANGELOG.md`; `docs/audit/ETAPA-00.md`; `docs/audit/CANDIDATOS.md`; `docs/audit/MATRIZ.md`; `docs/audit/FICHA-RUST-LIBP2P.md`; este registro.
- **Verificação:** leitura estática de API GitHub e fontes públicas; nenhum checkout ou teste/build executado. `git diff --check` passou.
- **Limites:** estado pontual de refs, PRs e check-runs; ausência de run não prova resultado de job não listado, e nenhum teste local declarado foi reproduzido. Sem mudança de nota, seleção, ADR ou arquitetura; Gate A00 PENDENTE.
