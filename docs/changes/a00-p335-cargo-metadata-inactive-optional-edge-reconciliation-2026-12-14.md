# Registro de mudança — arestas opcionais inativas no metadata (P335)

- **Data:** 14/12/2026.
- **Escopo:** testar os 37 nós metadata-only do perfil Freenet P292/Linux contra as features resolvidas e declarações opcionais dos packages pais.
- **Resultado:** filtrar arestas opcionais não ativadas e recomputar o alcance a partir dos 18 roots reproduziu exatamente os 534 nós de `cargo tree`; zero nós sobraram em qualquer direção. Os deltas de features agregadas continuam abertos.
- **Verificações:** `cargo metadata` e `cargo tree` offline/locked no container P321, manifest declarations e comparação de Package IDs; `git diff --check` passou. Sem build, teste, Nextest ou runtime.
- **Arquitetura:** sem mudança; sem alteração de código, dependências, snapshots ou ADRs.
