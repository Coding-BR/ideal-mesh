# Registro de mudança — cobertura integrada do rekey FIPS v0.5.3 (P280)

- **Data:** 14/12/2026.
- **Objetivo e aceite:** verificar no release candidato se há fixture integrada multi-peer com saturação/recusa do bucket EstablishedLink e retomada após refill/backoff.
- **Escopo/interfaces:** leitura estática do FIPS `v0.5.3`, commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`, em fontes do limiter, core FMP, handler e testes de Node/session.
- **Resultado:** o release testa o bucket EstablishedLink e o core em separado; também testa rekey real entre um par de nós com perda de `msg2` e progresso por resend. Nas fixtures dirigidas, não foi encontrado um caso que combine vários peers, recusa `RateLimit` no bucket compartilhado e retomada após refill/backoff.
- **Arquivos:** relatório P280; `README.md`; `CHANGELOG.md`; `docs/audit/ETAPA-00.md`; `docs/audit/CANDIDATOS.md`; `docs/audit/FICHA-FIPS.md`; `docs/audit/MATRIZ.md`; este registro.
- **Verificação:** revisão estática e conferência read-only do pin upstream. `git diff --cached --check` passou. Nenhum teste, build, benchmark ou tráfego foi executado.
- **Limites:** busca limitada às fixtures indicadas; não prova ausência em toda harness ou falha de runtime. Sem alteração de nota, seleção, arquitetura, ADR ou snapshot; Gate A00 PENDENTE.
