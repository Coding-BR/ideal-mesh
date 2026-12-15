# Registro de mudança — observador test-only do limiter FMP (P405)

- **Data:** 15/12/2026.
- **Objetivo:** definir o ponto de observação e a correlação por pacote para P292-FIP-02.
- **Mudança:** confirmar `start_handshake` como ponto único da decisão, propor contadores fixos sob `cfg(test)` e snapshots/deltas por fase; o dispatch serial permite evitar sincronização adicional.
- **Evidência:** leitura estática dos tipos, do wrapper, do handler e do dispatcher manual no pin FIPS v0.5.3.
- **Limites:** nenhum código, teste, build ou tráfego; clock seam, observador integrado e fixture permanecem pendentes.
- **Arquitetura:** sem mudança; nenhum snapshot atualizado.
