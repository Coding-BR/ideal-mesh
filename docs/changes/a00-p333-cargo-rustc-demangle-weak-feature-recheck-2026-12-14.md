# Registro de mudança — rechecagem de `rustc-demangle/std` (P333)

- **Data:** 14/12/2026.
- **Escopo:** verificar se a referência fraca `wasmtime-environ/std → rustc-demangle?/std` explica o feature extra no metadata Freenet `v0.2.177`.
- **Resultado:** `wasmtime-environ` não resolve `demangle`; a árvore inversa de `rustc-demangle@0.1.27` mostra apenas `backtrace`, sem feature no crate nem aresta vinda de `wasmtime-environ`. O extra metadata segue sem origem demonstrada.
- **Verificações:** árvore inversa `cargo tree` offline/locked e leitura estática dos manifests pinados; `git diff --check` passou. Nenhum build, teste, Nextest ou runtime foi executado.
- **Arquitetura:** sem mudança; sem alteração de código, dependências, snapshots ou ADRs.
