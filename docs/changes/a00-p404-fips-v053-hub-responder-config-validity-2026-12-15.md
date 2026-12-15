# Registro de mudança — configuração do hub responder FMP (P404)

- **Data:** 15/12/2026.
- **Objetivo:** conferir se a configuração de hub-responder proposta em P393/P399 é válida no pin FIPS.
- **Mudança:** explicitar `established_handshake_burst = Some(1)` e `established_handshake_rate = Some(1.0)` e delimitar o efeito de `u64::MAX` frente ao predicado `>=`.
- **Evidência:** leitura estática do validador, do builder do limiter, da fórmula de taxa e do trigger FMP no pin.
- **Limites:** nenhum teste/build/tráfego; teste-fonte existente não foi executado; fixture e seam permanecem pendentes.
- **Arquitetura:** sem mudança; nenhum snapshot atualizado.
