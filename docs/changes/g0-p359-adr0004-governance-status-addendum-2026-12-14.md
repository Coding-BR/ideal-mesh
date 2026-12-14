# Registro de mudança — adendo de status ao ADR-0004 (P359)

- **Data:** 14/12/2026.
- **Objetivo:** atualizar o status factual da ferramenta de governança sem remover ou reescrever o histórico append-only do ADR-0004.
- **Evidência:** P358 registra seis testes aprovados para `mesh-architecture 0.9.0` no GitHub Actions Linux; o run do commit `09c5924` também concluiu com sucesso.
- **Mudança:** adicionada nota posterior no final de ADR-0004 para esclarecer que “ainda não compilada” era o estado inicial, mantendo que o runtime de rede não foi iniciado.
- **Arquivos afetados:** ADR-0004, relatório P359, este registro, README e CHANGELOG.
- **Verificação:** `git diff --check`; CI do repositório será consultado após o push. Nenhum teste foi executado localmente nesta mudança.
- **Arquitetura:** sem mudança; nenhum snapshot atualizado.
- **Limite:** G0 da ferramenta não valida candidatos, não fecha P35 nem aprova A00.
