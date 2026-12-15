# Registro A00 P412 — observáveis de tráfego após cutover FMP

Data: 15/12/2026.

- **Objetivo:** completar estaticamente os observáveis de dados e heartbeat exigidos pelo P292-FIP-02.
- **Escopo:** helpers Node/FSP, heartbeat FMP manual, link stats e recepção autenticada no pin v0.5.3.
- **Risco tratado:** heartbeat enviado não comprova recepção; tráfego reverso sozinho não diferencia cutover concluído de sessão antiga.
- **Interfaces/arquitetura:** documentação apenas; nenhuma alteração de código/API, dependência, nota, seleção, ADR, snapshot ou arquitetura.
- **Aceite:** sessão/índices/pending, payload exato FSP nos dois sentidos e heartbeat recebido autenticadamente nos dois sentidos, verificados separadamente por peer.
- **Evidência:** teste de par recupera `msg2` e comprova dados bidirecionais; helper `rekey_parity` envia heartbeat via método test-accessível; receive stats são atualizados após `AEAD`.
- **Resultado:** acrescentei o refinamento ao P292. Não executei teste/build/tráfego; P292-FIP-02, P35 e Gate A00 permanecem pendentes.

[Análise P412](../analysis/A00-P412-FIPS-V053-FMP-POST-CUTOVER-TRAFFIC-OBSERVABILITY-2026-12-15.md) · [P399](../analysis/A00-P399-FIPS-V053-FMP-RETRY-SPACING-TRACE-2026-12-15.md).
