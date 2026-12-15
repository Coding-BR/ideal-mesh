# Registro de mudança — semântica do relógio fake FMP (P406)

- **Data:** 15/12/2026.
- **Objetivo:** fixar como a seam reancora e avança o refill sem alterar tokens nem misturar relógios do FMP.
- **Mudança:** definir instalação única após setup, reancoragem apenas de `last_refill`, avanço monotônico, encaminhamento a `try_acquire_at` e helpers temporais a evitar.
- **Evidência:** leitura estática de `TokenBucket`, `HandshakeRateLimiter` e cronograma P399 no pin v0.5.3.
- **Limites:** nenhum patch/teste/build/tráfego; a seam e a fixture seguem pendentes.
- **Arquitetura:** sem mudança; nenhum snapshot atualizado.
