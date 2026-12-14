# Registro de mudança — triagem de deltas de features Cargo (P329)

- **Data:** 14/12/2026.
- **Escopo:** três deltas sem atribuição completa na comparação ampla P326 no Freenet `v0.2.177` / Cargo 1.95.0.
- **Resultado:** manifests pinados relacionam `phc/alloc` e `spki/alloc` a `base64ct/alloc`; `bytes` e `futures-core` declaram `portable-atomic/require-cas` em dependências opcionais; `wasmtime-environ/std` contém `rustc-demangle?/std`. A proveniência exata por aresta segue candidata.
- **Decisão:** registrar features do tree, features de metadata e declarações como proveniências separadas; manter `resolved_features` sem definição escolhida.
- **Verificações:** consulta `cargo metadata/tree --offline --locked` no container sem rede e leitura estática de manifests; todos os 11 archives consultados conferiram com Cargo.lock. `git diff --check` passou. Nenhum build ou teste foi executado.
- **Arquitetura:** sem mudança; sem alteração de código, dependências, snapshot ou ADR.
