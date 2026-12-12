# A00 P178 — canal fechado na tarefa garbage cleanup do Freenet

- **Data:** 12/12/2026
- **Objetivo:** revisar o PR Freenet #6791, incluído em `v0.2.177`.
- **Escopo:** fechamento do canal `new_transactions`, task monitorada e teste de regressão.
- **Resultado:** `None` encerra o loop e estaciona a task, evitando spin sem produzir saída inesperada no `BackgroundTaskMonitor`. O gatilho ocorre após todos os senders locais serem descartados.
- **Limites:** NodeP2P mantém o OpManager durante o loop; não há caminho de peer demonstrado. Em runtime reutilizado, a task estacionada pode reter estado até ser descartada, comportamento de lifetime também presente no loop anterior. O timeout do teste não cancela explicitamente o thread de runtime em caso de spin.
- **Verificação:** leitura estática do fonte e do teste; nenhum script, build ou teste executado. PR declara 1.194 testes `node::`, clippy, mutation checks e 23 checks; não reproduzidos. Tag sem assinatura verificável.
- **Decisão:** nenhuma nota muda; matriz N/D e Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** [A00-P178-FREENET-GARBAGE-CLEANUP-CLOSED-CHANNEL-REVIEW-2026-12-12.md](../analysis/A00-P178-FREENET-GARBAGE-CLEANUP-CLOSED-CHANNEL-REVIEW-2026-12-12.md).
