# Registro de mudança — rechecagem anti-replay ARM32 no FIPS (P290)

- **Data:** 14/12/2026.
- **Objetivo e aceite:** revalidar P205/P211 no head atual do FIPS, identificar a cobertura de regressão existente e conferir o CI do mesmo SHA.
- **Escopo/interfaces:** source `ReplayWindow`, testes-fonte e job Android no commit `10c95bf451af0ee4115f55a8a126242eec0b91aa`; sem mudanças upstream.
- **Risco:** narrowing de `u64` para `usize` pode aliasar diferença acima de `2^32` em ARM32 e admitir novamente um frame antigo autenticado. É análise estática, sem bypass de AEAD ou exploração prática demonstrados.
- **Resultado:** o padrão de conversão permanece; os testes não cobrem a sequência de alias; o job armv7 roda Clippy da biblioteca, não testes de replay. O CI público do SHA terminou com sucesso, sem demonstrar runtime ARM32 para essa lógica.
- **Arquitetura:** sem mudança; ADRs/snapshots mantidos, matriz N/D e Gate A00 pendente.
- **Arquivos:** relatório P290, este registro, `README.md`, `CHANGELOG.md`, `docs/audit/ETAPA-00.md`, `docs/audit/CANDIDATOS.md`, `docs/audit/MATRIZ.md` e `docs/audit/FICHA-FIPS.md`.
- **Verificação:** source, testes e workflow públicos consultados por SHA imutável; run e job de CI associados ao mesmo SHA. `git diff --check`; nenhum teste ou build executado localmente.
- **Limites:** cenário ARM32 deduzido estaticamente; não medi alcance operacional nem alterei ou executei código do FIPS.
