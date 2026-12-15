# Registro de mudança — traço multi-peer do limiter FMP (P393)

- **Data:** 14/12/2026.
- **Objetivo:** converter P383/P392 num traço concreto para o aceite multi-peer, refill, perdas seletivas, retry e cutover do P292-FIP-02.
- **Escopo:** leitura estática do FIPS v0.5.3 no SHA `f4a5b4a8e61e340e6be7551608109a5c399f8353`, incluindo topologia configurável, cadência/retry e handler de msg1.
- **Resultado:** fixture proposta com hub e três spokes; disputa simultânea no bucket EstablishedLink comum; contadores test-only para admissão/RateLimit/PendingLimit; perdas distintas antes do handler e depois do msg2; refill e retry coordenados por relógios separados; cutover e tráfego autenticado nos dois sentidos.
- **Limites:** desenho estático, sem teste/build/tráfego e sem patch upstream. P292-FIP-02, seam, Gate A00 e P35 continuam pendentes.
- **Verificação:** source local pinado e limpo; leitura do setup multi-node, classificação do msg1, `check_rekey`, retry ladder e dispatcher.
