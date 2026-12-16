# P494 — verificação local do ambiente Android

- **Objetivo** — identificar pré-requisitos de build Android para o plano P493.
- **Escopo** — inventário Rust somente leitura de SDK, NDK, ferramentas e alvos instalados, com ensaio isolado de compilação nativa.
- **Riscos** — presença de arquivos não comprova compilação, compatibilidade ou dispositivo disponível.
- **Interfaces** — comando local de diagnóstico sem endereços, chaves ou identificadores de aparelhos.
- **Aceite** — testar inventário com diretórios sintéticos e registrar o resultado no host atual.
- **Arquitetura** — sem mudança no runtime ou na decisão A00.
- **Reversão** — remover a ferramenta e seus links.

## Evidências de 16/12/2026

No Windows local foram encontradas cinco plataformas com `android.jar`, três versões de build-tools com `aapt2`, três NDKs com clang para o host, ADB, Java e javac. O alvo Rust `aarch64-linux-android` não estava instalado e foi adicionado à toolchain 1.100.1. `link.exe` não estava no PATH, impedindo executar o binário Rust no Windows por essa toolchain.

`cargo fmt --all -- --check`, `cargo check --offline --locked -p mesh-platform-check` e Clippy do pacote passaram no Windows. Em Linux, os dois testes unitários e a execução do binário passaram via `rustc` isolado em contêiner sem rede. O inventário no contêiner retornou 2, como esperado para um ambiente sem SDK. O teste via Cargo no contêiner não resolveu a dependência de outro membro do workspace no cache offline.

O ensaio `android_abi_smoke.rs` compilou com NDK 27.1.12297006 para AArch64 e API 21. A inspeção confirmou ELF64, AArch64 e o símbolo exportado `ideal_mesh_abi_smoke_version`. SHA-256 do artefato local `6B3C2F5C2ED5E7F6F3BEF5505EAA943F842637D442087F9550F1DF8FCE19B55F`. O artefato não é distribuído. O hash pode variar entre builds.

Nenhum APK foi compilado e nenhum aparelho foi conectado. A integração móvel permanece sujeita às decisões de P493. Sem mudança de arquitetura ou runtime.
