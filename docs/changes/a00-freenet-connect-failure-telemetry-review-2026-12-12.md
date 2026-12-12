# A00 P177 — telemetria de rejeição CONNECT do Freenet

- **Data:** 12/12/2026
- **Objetivo:** revisar o PR Freenet #6815, incluído em `v0.2.177`.
- **Escopo:** contadores de rejeição CONNECT, gauge de conexões transitórias a gateways, schema `router_snapshot` e testes-fonte.
- **Resultado:** campos agregados são associados ao `peer_id` local no snapshot de cinco minutos; contadores são globais ao processo e podem agregar múltiplos Nodes. Possível interferência de teste paralelo com delta exato, não reproduzida.
- **Verificação:** leitura estática do fonte e dos testes relacionados; nenhum script, build ou teste executado. PR declara 23 checks aprovados; não reproduzidos. Tag sem assinatura verificável.
- **Decisão:** nenhuma nota muda; matriz N/D e Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** [A00-P177-FREENET-CONNECT-FAILURE-TELEMETRY-REVIEW-2026-12-12.md](../analysis/A00-P177-FREENET-CONNECT-FAILURE-TELEMETRY-REVIEW-2026-12-12.md).
