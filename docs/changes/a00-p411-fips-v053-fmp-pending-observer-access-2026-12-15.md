# Registro A00 P411 — getters existentes para observar a pending responder

Data: 15/12/2026.

- **Objetivo:** confirmar o caminho de inspeção test-only da sessão responder de A no harness FMP.
- **Escopo:** leitura estática de Node::get_peer, getters de ActivePeer, visibilidade de RekeyRole e usos no harness/testes.
- **Risco tratado:** evitar confundir pending_count() (slot transitório do limiter) com sessão de rekey; evitar criar accessor de produção sem necessidade.
- **Interfaces/arquitetura:** apenas documentação; a fixture interna pode consultar getters públicos e pub(crate) existentes. Sem mudança de API, código, dependência, nota, seleção, ADR, snapshot ou arquitetura.
- **Aceite:** snapshot de papel responder, presença da sessão e índices em T0/T3, msg2 byte-idêntico e limpeza/cutover após frame autenticado; execução continua pendente.
- **Evidência:** get_peer retorna &ActivePeer; pending_new_session, pending_our_index, pending_their_index são públicos; pending_role/RekeyRole são crate-private e acessíveis dentro da fixture da crate. spanning_tree.rs já usa o getter.
- **Resultado:** P292 refinado sem seam novo. Nenhum teste/build/fixture foi executado. P292-FIP-02, P35 e Gate A00 seguem pendentes.

[Análise P411](../analysis/A00-P411-FIPS-V053-FMP-PENDING-OBSERVER-ACCESS-2026-12-15.md) · [P410](../analysis/A00-P410-FIPS-V053-FMP-LIMITER-VS-PROTOCOL-PENDING-2026-12-15.md).
