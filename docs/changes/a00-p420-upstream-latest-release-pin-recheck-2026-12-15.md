# Registro A00 P420 — rechecagem dos pins de release

Data: 15/12/2026.

- **Objetivo:** comparar os três pins do P292 com os releases mais recentes exibidos pelos upstreams.
- **Escopo:** páginas oficiais de releases e resolução read-only das três tags por git ls-remote.
- **Resultado:** FIPS v0.5.3, Freenet core v0.2.177 e rust-libp2p v0.57.1 continuam sendo os releases mais recentes exibidos e seus commits coincidem com os pins P292.
- **Limite:** branches móveis não foram consultadas; isso não fecha a execução comparativa, Gate A00, P35, licença ou revisão independente.
- **Verificação:** sem clone, build, teste, benchmark ou tráfego de candidato; sem alteração de código ou norma.

[Análise P420](../analysis/A00-P420-UPSTREAM-LATEST-RELEASE-PIN-RECHECK-2026-12-15.md) · [P292](../analysis/A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md) · [P409](../analysis/A00-P409-PRIORITY-CANDIDATES-GATE-READINESS-REBASELINE-2026-12-15.md).
