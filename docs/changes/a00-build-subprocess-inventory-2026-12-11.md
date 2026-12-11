# A00 P34 — subprocessos nos perfis Linux

O catálogo de `cargo metadata` foi restringido pelas árvores P25, reconstruindo 44/56/28 alvos `custom-build`. A leitura identificou consultas Git locais, probes de Rust e wrappers configuráveis, o ramo opcional `flatc`/`cargo fmt` do Freenet, o build nativo do jemalloc e helpers de toolchain do AWS-LC. Nenhum subprocesso foi executado; a leitura combinada P32/P34 não encontrou fetch remoto direto.

Relatório [P34](../analysis/A00-P34-BUILD-SUBPROCESS-INVENTORY-2026-12-11.md). Sem build ou testes; gate A00 permanece pendente.
