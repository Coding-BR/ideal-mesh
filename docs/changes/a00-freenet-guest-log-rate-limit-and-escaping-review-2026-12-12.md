# A00 P168 — revisão de limite e escape de logs Freenet

- **Data:** 12/12/2026
- **Objetivo:** revisar o PR #6822 da release Freenet `v0.2.177`, que limita e escapa logs de contratos/delegates.
- **Escopo:** `native_api.rs`, orçamento por invocação/chave/nó, resumos, escape de texto, diagnósticos host e avisos do secret store; fonte fixada no commit `725d894a545d5c80abed12f53253413d800f336f`.
- **Resultado:** 100 linhas ordinárias por invocação, 200 por chave/janela, 2.000 globais mais reserva de 500; até 110 resumos por janela. Texto do guest é escapado e limitado a 1 KiB mais marcador.
- **Limites:** janelas fixas podem duplicar taxa em janela móvel; LRU de 1.024 reinicia estado por chave sob expulsão e a reserva não garante justiça. Warnings do secret store usam contadores de potência de dois e erros de leitura aparecem uma vez por chamada, fora do teto global. O scan-fonte não acompanha callees em outros arquivos.
- **Verificação:** leitura estática da fonte e dos testes-fonte; o PR declara 11.687 testes aprovados e repetições de `native_api`, não executados aqui. Sem build, fuzzing ou medição de logs/disco.
- **Decisão:** nenhuma nota ou dependência muda; matriz N/D e Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** `docs/analysis/A00-P168-FREENET-GUEST-LOG-RATE-LIMIT-AND-ESCAPING-REVIEW-2026-12-12.md`.
