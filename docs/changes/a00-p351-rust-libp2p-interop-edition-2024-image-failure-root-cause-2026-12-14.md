# Registro de mudança — causa das falhas de imagem rust-libp2p (P351)

- **Data:** 14/12/2026.
- **Objetivo:** separar a causa de cada falha `cargo chef prepare` observada no P350, cruzando logs, Dockerfiles e manifest do workspace no mesmo commit candidato.
- **Resultado:** Chromium usa Rust 1.88, mas baixa `cargo-chef` v0.1.62 cujo parser rejeita Edition 2024; native usa uma imagem com Cargo 1.84.0, abaixo do `rust-version = 1.88.0` do workspace. Os dois testes de transporte foram pulados.
- **Próxima tentativa:** atualizar/fixar Cargo e `cargo-chef` em versões compatíveis com os manifests Edition 2024 e repetir os jobs; não há execução ou aprovação resultante deste registro.
- **Fontes:** [relatório P351](../analysis/A00-P351-RUST-LIBP2P-INTEROP-EDITION-2024-IMAGE-FAILURE-ROOT-CAUSE-2026-12-14.md), [P350](../analysis/A00-P350-RUST-LIBP2P-INTEROP-ACTION-PIN-RECONCILIATION-2026-12-14.md).
- **Verificações:** leitura dos logs dos jobs 116689512311/116689512614 e dos Dockerfiles, manifests e commit fixado. Nenhum build, teste, container ou script executado.
- **Arquitetura:** sem mudança; Gate A00 e P35 permanecem pendentes.
