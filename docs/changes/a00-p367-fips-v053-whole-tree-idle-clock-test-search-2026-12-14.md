# Registro de mudança — busca ampliada de testes de relógio idle no FIPS v0.5.3 (P367)

- **Data:** 14/12/2026.
- **Objetivo:** ampliar a busca P366 para toda a árvore Rust do release v0.5.3 no SHA `f4a5b4a8e61e340e6be7551608109a5c399f8353`.
- **Escopo:** busca estática das referências ao purge idle, dos hooks de clock nos testes e do cenário de rekey/cutover após silêncio.
- **Resultado:** chamadas executáveis a `purge_idle_sessions` foram localizadas em `src/node/tests/session.rs`; `disconnect.rs` contém somente comentário. Os testes do purge passam timestamps explícitos. Não foram encontrados nos testes hooks/casos de mudança do relógio civil. O teste de cutover descrito como posterior ao timeout manipula timestamps de rekey e não chama o purge. Conclusão limitada à árvore Rust e às buscas especificadas.
- **Arquivos afetados:** relatório P367, este registro, README, CHANGELOG, ETAPA-00, CANDIDATOS, MATRIZ e ficha FIPS.
- **Verificação:** SHA do checkout conferido; leitura e busca estática, sem build/teste/candidato. `git diff --check`; CI do Ideal Mesh será automática após push e não valida o FIPS.
- **Arquitetura:** sem mudança; ADRs, snapshots, notas, seleção, requisitos, interfaces e pins inalterados.
- **Limites:** padrões lexicalmente não encontrados não excluem toda abstração indireta ou mecanismo externo à árvore Rust. P35 e Gate A00 continuam pendentes.
