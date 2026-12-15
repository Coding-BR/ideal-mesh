# Registro de mudança — agenda do driver de retry FMP (P407)

- **Data:** 15/12/2026.
- **Objetivo:** confirmar que o driver implementa os horários e a perda pré-handler planejados em P399.
- **Mudança:** registrar que o resend usa `now_ms` explícito, emite no máximo um pacote por candidato/chamada e só avança retry/deadline após envio bem-sucedido.
- **Evidência:** leitura estática do driver, snapshot ActivePeer, decisão FMP e tick loop no pin v0.5.3.
- **Limites:** nenhum teste/build/tráfego; não há fixture integrada executada.
- **Arquitetura:** sem mudança; nenhum snapshot atualizado.
