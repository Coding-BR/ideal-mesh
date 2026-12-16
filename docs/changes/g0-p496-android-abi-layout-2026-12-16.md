# P496 — verificação do layout ABI da sonda

- **Objetivo** — proteger os layouts usados pela FFI de P495.
- **Escopo** — assertivas de compilação Rust para callbacks, caminho de dados e buffer de janela.
- **Risco** — offsets corretos não substituem testes de ciclo de vida no dispositivo.
- **Aceite** — comparar os offsets e tamanhos com os cabeçalhos do NDK e compilar o alvo Android.
- **Arquitetura** — sem mudança no runtime ou na decisão A00.
- **Reversão** — remover as assertivas e este registro.

O compilador do NDK 27.1.12297006 aceitou as assertivas equivalentes sobre `native_activity.h` e `native_window.h` para AArch64. O Clippy do alvo Android passou. A verificação cobre os layouts usados, sem nova execução no dispositivo.
