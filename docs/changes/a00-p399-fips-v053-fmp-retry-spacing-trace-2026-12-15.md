# Registro de mudança — sequência de retry do limiter FMP (P399)

- **Data:** 15/12/2026.
- **Objetivo:** fixar uma ordem determinística para os retries da fixture multi-peer P393, combinando contenção do bucket compartilhado, perda de msg1 antes do handler e recuperação de msg2 perdido.
- **Escopo:** revisão estática da agenda `now_ms`, do backoff e da classificação de msg1 no pin FIPS v0.5.3.
- **Resultado:** traço proposto com bucket EstablishedLink burst 1/refill 1 token/s: T0 aceita A e recusa B/C; T1 descarta o retry de A antes do handler; T2 recupera B; T3 reenvia para A a resposta msg2 retida; T4 recupera C. Deltas previstos ao fim: 4 admitidos, 2 `RateLimit`, 0 `PendingLimit`.
- **Limites:** o clock fake do limiter, observador e fixture ainda não foram implementados nem executados. P292-FIP-02 segue pendente; nenhum teste, build ou tráfego foi feito.
- **Arquitetura:** sem mudança arquitetural, de código ou de dependências; nenhum snapshot atualizado.
