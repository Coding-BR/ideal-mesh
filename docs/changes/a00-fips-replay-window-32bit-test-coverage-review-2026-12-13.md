# A00 P211 — cobertura de testes da replay window ARM32 no FIPS `master`

- **Objetivo e escopo:** comparar os testes-fonte de `ReplayWindow` e os jobs CI no SHA `f89d36765d0e2acf028aea2e5a82481036c13052`, em complemento a P205/P206.
- **Mudança:** criado o relatório [A00-P211](../analysis/A00-P211-FIPS-REPLAY-WINDOW-32BIT-TEST-COVERAGE-REVIEW-2026-12-13.md). Os testes cobrem cenários comuns e limites, mas não um counter antigo rechecado após diferença acima de `2^32`; o job ARMv7 executa Clippy da biblioteca, enquanto a suíte executa em Ubuntu nativo.
- **Limite:** lacuna de cobertura, não falha observada em execução. Um teste de regressão para 32 bits foi apenas proposto; não foi adicionado ou executado. P205 permanece como achado estático. Sem nota, arquitetura ou adoção alteradas; Gate A00 pendente.
- **Arquivos/índices:** relatório P211, este registro, `CHANGELOG.md`, `docs/audit/ETAPA-00.md`, `docs/audit/MATRIZ.md`, `docs/audit/CANDIDATOS.md` e `docs/audit/FICHA-FIPS.md`.
