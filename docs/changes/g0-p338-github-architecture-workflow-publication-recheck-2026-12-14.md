# Registro de mudança — rechecagem do workflow público (G0 P338)

- **Data:** 14/12/2026.
- **Objetivo:** confirmar se o workflow de arquitetura, inicialmente ausente do branch público por falta de escopo, foi publicado depois.
- **Evidência:** origin/main no repositório Coding-BR/ideal-mesh aponta ao commit P337; o caminho .github/workflows/architecture.yml existe local e remotamente; os dois objetos têm blob SHA-1 7a35b6ce511a2ff6e6f0aa55e1f73c83c4afd227.
- **Resultado:** o workflow foi publicado no commit 48c8238 e atualizado no commit 3268d28. A nota de ausência do baseline descreve o estado inicial, não o estado atual.
- **Verificações:** leitura local/remota do Git e comparação dos blob IDs; nenhuma execução de workflow, build ou teste.
- **Arquitetura:** sem mudança; sem alteração do workflow, código, dependências, snapshots ou ADR.

[Relatório P338](../analysis/G0-P338-GITHUB-ARCHITECTURE-WORKFLOW-PUBLICATION-RECHECK-2026-12-14.md).
