# Registro de mudança — execução G0 do GitHub Actions (P358)

- **Data:** 14/12/2026.
- **Objetivo:** consultar o CI do commit P357 já enviado a `origin/main` e registrar o resultado verificável da ferramenta de governança.
- **Fonte:** SHA `be90184f1f34024fc4b1cb1cd44f2c676be7739d`; workflow `Architecture documentation`; run [49392064878](https://github.com/Coding-BR/ideal-mesh/actions/runs/49392064878).
- **Ambiente:** GitHub Actions `ubuntu-latest`, Rust 1.100.1, checkout pinned em `3d3c42e5aac5ba805825da76410c181273ba90b1`.
- **Resultado observado:** job `validate` concluído com sucesso; `cargo fmt --all -- --check`; `cargo test --locked --workspace` com 6 aprovados e 0 falhas; nove snapshots validados; diff 0.8→0.9, atlas e checagem de reprodutibilidade do HTML aprovados.
- **Limites:** o log mostra acesso ao índice crates.io e downloads. Não é execução P35 offline, nem build/teste dos três candidatos ou aprovação A00. ARM32, suites candidatas, interop e benchmark não foram cobertos.
- **Arquivos afetados:** novo relatório P358, este registro, README e CHANGELOG.
- **Arquitetura:** sem mudança; snapshot v0.9 não foi alterado.
