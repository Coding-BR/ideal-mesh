# Registro de mudança — relógio e observador do limiter FMP (P396)

- **Data:** 15/12/2026.
- **Objetivo:** fechar o desenho test-only necessário para controlar refill e observar decisões no mesmo HandshakeRateLimiter usado por `handle_msg1`.
- **Escopo:** leitura estática do FIPS v0.5.3 no SHA `f4a5b4a8e61e340e6be7551608109a5c399f8353`, incluindo `TokenBucket`, wrapper FMP, ordem das recusas e helpers de teste.
- **Resultado:** especifica relógio monotônico reancorado sem alterar tokens; `start_handshake` usa o instante fake somente em testes; contadores test-only por classe/resultado; e evita helpers de inspeção que chamam `Instant::now()` enquanto a seam está ativa.
- **Limites:** desenho, sem patch upstream, build ou execução. Não prova refill, competição, retries ou cutover. P292-FIP-02, Gate A00 e P35 continuam pendentes.
- **Arquitetura:** sem mudança arquitetural, de código ou de dependências.
