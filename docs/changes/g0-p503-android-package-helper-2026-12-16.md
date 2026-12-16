# P503 — empacotamento local da sonda Android

- **Objetivo** — reproduzir o APK não assinado de P495 com um comando Rust.
- **Escopo** — Windows, Android arm64, SDK 35, NDK 27.1.12297006 e build-tools 36.0.0. Sem instalação ou acesso à rede.
- **Riscos** — o APK de diagnóstico não implementa o protocolo. Ferramentas locais devem ser confiáveis.
- **Interfaces** — Cargo, NDK, aapt2, jar e zipalign locais.
- **Aceite** — compilar offline, empacotar, validar alinhamento e conferir manifesto e ABI.
- **Arquitetura** — sem mudança de runtime, dependências de produção ou gates.
- **Reversão** — remover a ferramenta e suas referências. Artefatos permanecem em target.

## Uso e evidências

Na raiz do workspace Windows x86_64, execute `cargo run --offline --locked -p mesh-android-package`. Configure `ANDROID_HOME` ou `ANDROID_SDK_ROOT` e disponibilize o JDK com `jar` no PATH. O alvo Rust `aarch64-linux-android` e as versões de SDK, NDK e build-tools acima devem estar instalados. As dependências Cargo precisam estar no cache local.

Sem linker MSVC, use a alternativa GNU LLVM de [P499](g0-p499-windows-gnu-llvm-toolchain-2026-12-16.md). Com o linker `rust-lld` configurado como naquele registro, execute `cargo +1.100.1-x86_64-pc-windows-gnullvm run --offline --locked -p mesh-android-package`. Instale o alvo Android nessa mesma toolchain.

O comando cria uma pasta de saída exclusiva em `target/android-probe-package`, compila a sonda, empacota a biblioteca e verifica alinhamento, pacote, atividade, ABI, versões SDK, modo de depuração e ausência de permissões. Ele não assina nem instala o APK.

O empacotamento completo passou no Windows local com a toolchain GNU LLVM de P499. O teste unitário do empacotador e o Clippy com a toolchain padrão passaram. O APK não foi instalado nesta execução. A sonda continua sem rede.

Na revisão do PR, `cargo check --workspace --offline --locked` passou com GNU LLVM. Na toolchain MSVC, a checagem do workspace parou por ausência de `link.exe`. A formatação, o Clippy dos três pacotes Android e cinco testes unitários passaram. Argumentos inválidos e ausência de SDK retornaram erro. A suíte completa do workspace não foi executada localmente.
