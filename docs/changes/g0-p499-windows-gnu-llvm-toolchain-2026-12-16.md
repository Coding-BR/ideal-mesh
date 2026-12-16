# P499 — testes locais no Windows

- **Objetivo** — executar ferramentas Rust no Windows sem o linker MSVC disponível no host.
- **Escopo** — toolchain alternativa isolada, sem alterar a toolchain padrão do projeto.
- **Risco** — o alvo GNU LLVM tem diferenças de ABI e dependências nativas. O resultado não valida builds MSVC nem o runtime.
- **Aceite** — executar os testes dos dois pacotes Android e o inventário em Windows.
- **Arquitetura** — sem mudança de runtime, dependências ou decisões A00.
- **Reversão** — remover a toolchain alternativa se não for mais necessária.

## Resultado

Foi instalada a toolchain `1.100.1-x86_64-pc-windows-gnullvm` com `rust-mingw` e o alvo Android. Com `rust-lld`, os quatro testes unitários de `mesh-platform-check` e `mesh-android-probe` passaram no Windows. O inventário retornou `inventory_complete=true`. Ele continua informando `build_verified=false`, pois inventário não é build.

A configuração padrão MSVC permanece fixada em `rust-toolchain.toml`. Não houve nova conexão de rede entre aparelhos. Consulte a [documentação Rust](https://doc.rust-lang.org/rustc/platform-support/windows-gnullvm.html) e as [instruções locais](../../tools/mesh-platform-check/README.md).
