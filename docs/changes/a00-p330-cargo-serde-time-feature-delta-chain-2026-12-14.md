# Registro de mudança — cadeia de deltas serde/time Cargo (P330)

- **Data:** 14/12/2026.
- **Escopo:** relação entre os deltas P326/P328 de `serde_with`, `time`, `deranged`, `time-macros` e `serde_json` no Freenet `v0.2.177`.
- **Resultado:** manifests confirmam a cascata `time/serde-well-known → time/serde → deranged/serde,time-macros/serde`. `serde_json/alloc` e a origem de `time/serde-well-known` permanecem candidatos às referências fracas de `serde_with`; os arquivos de features `json` e `time_0_3` não estão ativos no tree selecionado.
- **Decisão:** registrar a cascata downstream como explicada e manter as features raiz sem atribuição por aresta até fechar o crosswalk.
- **Verificações:** consulta Cargo offline/locked e leitura de manifests; os cinco archives consultados conferiram com Cargo.lock. `git diff --check` passou. Nenhum build/teste foi executado.
- **Arquitetura:** sem mudança; sem alteração de código, dependências, snapshot ou ADR.
