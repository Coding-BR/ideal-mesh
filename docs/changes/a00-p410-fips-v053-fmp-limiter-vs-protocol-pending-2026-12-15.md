# Registro A00 P410 — semântica de pending no limiter FMP

Data: 15/12/2026.

- **Objetivo:** separar o slot RAII de handler em voo do estado de rekey responder persistido em `ActivePeer`, refinando o caso P292-FIP-02/P399.
- **Escopo:** leitura estática do source FIPS v0.5.3 pinado, do teste do guard e do dispatcher serial do harness.
- **Risco tratado:** `pending_count()` mede handlers em voo; não mede a pending Noise/msg2 retida. `PendingLimit=0` no cenário sequencial não comprova capacidade concorrente.
- **Interfaces/arquitetura:** só documentação. Sem mudança de API, código, dependência, nota, seleção, ADR, snapshot ou arquitetura.
- **Aceite:** P292-FIP-02 distingue decisões do limiter, duração do slot e retenção/cutover do estado de rekey; caso de saturação concorrente permanece separado.
- **Evidência:** `start_handshake` incrementa após admissão, `PendingHandshake::drop` libera, `handle_msg1` mantém `_slot` até retornar e `ActivePeer::answer_rekey` mantém sessão/answer até frame autenticado ou expiração do hold. O harness processa os handlers com `await` sequencial.
- **Resultado:** refinei P292, ficha FIPS e histórico com esses limites. Nenhum teste, build, fixture, script, benchmark ou tráfego foi executado. P292-FIP-02, P35 e Gate A00 seguem pendentes.

[Análise P410](../analysis/A00-P410-FIPS-V053-FMP-LIMITER-VS-PROTOCOL-PENDING-2026-12-15.md) · [Plano P292](../analysis/A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md).
