# Registro A00 P413 — ordem do setup FSP na fixture FMP

Data: 15/12/2026.

- **Objetivo:** garantir sessão FSP para os witnesses de dados pós-cutover de P412 e preservar a idade mínima do peer FMP.
- **Escopo:** harness da árvore, caches, `Node::initiate_session` e controle de dados baseline.
- **Risco tratado:** `run_tree_test_with_configs` cria peers FMP, mas não sessão FSP; enviar TUN sem preparar sessão produz um teste inválido. Backdate deve acontecer depois do setup e preflight.
- **Interfaces/arquitetura:** documentação apenas. Nenhuma API, código, dependência, nota, seleção, ADR, snapshot ou arquitetura muda.
- **Aceite:** estabelecer FSP por spoke, provar dados nos dois sentidos antes e após rekey, backdate ambos ActivePeer somente depois e capturar baseline do observador após setup.
- **Evidência:** `test_tun_outbound_established_session` inicia FSP após FMP; `aged_link_pair` confirma a sessão, dados baseline bidirecionais e backdate posterior.
- **Resultado:** refinado P292 com uma ordem de preparação repetível. Nenhum teste/build/fixture foi executado; P292-FIP-02, P35 e Gate A00 continuam pendentes.

[Análise P413](../analysis/A00-P413-FIPS-V053-FMP-FSP-SESSION-SETUP-ORDER-2026-12-15.md) · [P412](../analysis/A00-P412-FIPS-V053-FMP-POST-CUTOVER-TRAFFIC-OBSERVABILITY-2026-12-15.md).
