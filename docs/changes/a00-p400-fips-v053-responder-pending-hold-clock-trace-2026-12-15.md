# Registro de mudança — hold da pending responder no traço FMP (P400)

- **Data:** 15/12/2026.
- **Objetivo:** confirmar se a pending do responder que guarda o msg2 para A permanece válida entre T0 e T3 em P399.
- **Escopo:** rastreamento estático de answer_rekey, pending_since, pending_hold, snapshot e decisão RetirePending no FIPS v0.5.3 pinado.
- **Resultado:** com defaults, o hold é 120 s (max entre retenção/drain de 120 s e silêncio de link de 64 s). O avanço lógico de 3 s dos clocks de teste não avança o Instant real de pending_since; sem espera real, a pending continua dentro do hold para T3.
- **Limites:** conclusão condicional à fixture não inserir espera real de longa duração; nenhum teste/build/tráfego foi executado. P292-FIP-02 permanece pendente.
- **Arquitetura:** sem mudança arquitetural, de código ou de dependências; nenhum snapshot atualizado.
