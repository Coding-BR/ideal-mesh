# Registro A00 P421 — rechecagem das branches upstream

Data: 15/12/2026.

- **Objetivo:** atualizar os ponteiros móveis registrados em P360 e separar deltas de branch dos pins de release P292.
- **Escopo:** refs públicas e comparação de commits em FIPS, Freenet core e rust-libp2p.
- **Resultado:** FIPS master avançou cinco commits sem caminhos Rust alterados no intervalo; Freenet main avançou um commit com unsubscribe seletivo de contrato e testes associados; rust-libp2p master permaneceu no mesmo SHA.
- **Limite:** não houve leitura completa do patch Freenet nem execução de candidato/testes upstream; releases, notas e seleção permanecem como antes.
- **Verificação:** só leitura, sem clone, build, teste, benchmark ou tráfego.

[Análise P421](../analysis/A00-P421-UPSTREAM-BRANCH-HEAD-RECHECK-2026-12-15.md) · [P360](../analysis/A00-P360-UPSTREAM-REFERENCE-REBASELINE-2026-12-14.md) · [P420](../analysis/A00-P420-UPSTREAM-LATEST-RELEASE-PIN-RECHECK-2026-12-15.md).
