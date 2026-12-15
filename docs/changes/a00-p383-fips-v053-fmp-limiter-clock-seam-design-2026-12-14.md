# Registro de mudança — desenho da seam de relógio FMP (P383)

- **Data:** 14/12/2026.
- **Objetivo:** definir como controlar refill do bucket FMP no futuro teste multi-peer de P292-FIP-02.
- **Escopo:** TokenBucket, HandshakeRateLimiter, construção de Node, agenda dos retries e observação do resultado de handle_msg1 no FIPS v0.5.3.
- **Resultado:** TokenBucket já aceita Instant explícito; HandshakeRateLimiter usa Instant::now sem seam. Como o Node cria os buckets antes do teste, a seam proposta reancora ambos ao relógio controlado, preservando os tokens. O relógio de now_ms dos retries é um domínio separado. Contadores de teste devem distinguir admissão, RateLimit e PendingLimit.
- **Riscos/limites:** proposta estática, plausível mas não compilada nem exercitada. Não modifica o FIPS upstream nem o comportamento de produção.
- **Interfaces afetadas:** critério documental P292-FIP-02. Sem alteração de código, dependências, arquitetura, SPEC, ADR, snapshot, notas ou seleção.
- **Verificação:** leitura das fontes upstream no commit f4a5b4a8e61e340e6be7551608109a5c399f8353; diff documental e git diff --check.
- **Aceite:** desenho registrado; P292-FIP-02, Gate A00 e aceite P35 continuam pendentes.
