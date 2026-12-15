# Registro de mudança — rechecagem do relógio e limiter FMP (P382)

- **Data:** 14/12/2026.
- **Objetivo:** esclarecer se a integração release com refill controlado exercita o limiter compartilhado de msg1 FMP do P292-FIP-02.
- **Escopo:** limiter HandshakeRateLimiter, handler de handshake FMP, rekey/heartbeat e testes de SessionSetup no FIPS v0.5.3.
- **Resultado:** testes de bucket FMP são unitários; o refill unitário dorme em tempo real. A integração de rekey perde respostas num único par. O cenário de refill com relógio pausado e contador cobre SessionSetupRateLimiter, que é por link e usa handler separado; não cobre o bucket FMP compartilhado.
- **Riscos/limites:** lacuna de cobertura nas fixtures dirigidas, sem falha operacional demonstrada. Revisão estática; nenhum teste, build, tráfego ou candidato executado.
- **Interfaces afetadas:** documentação de análise e critérios P292. Sem alteração de código, dependências, arquitetura, SPEC, ADR, snapshot, notas ou seleção.
- **Verificação:** leitura dos arquivos upstream no commit fixado f4a5b4a8e61e340e6be7551608109a5c399f8353; diff documental revisado e git diff --check.
- **Aceite:** registro concluído; P292-FIP-02, Gate A00 e aceite P35 continuam pendentes.
