# A00 P474 — execução sintética de replay em ARM32

- **Objetivo** — executar o ensaio P473 em um processo ARMv7 com `usize::BITS == 32`.
- **Escopo** — código próprio e modelos sintéticos em emulação de espaço de usuário, com toolchain Rust fixada.
- **Riscos** — emulação compartilha o kernel do host e não comprova isolamento P35, comportamento do FIPS ou desempenho em hardware ARM.
- **Interfaces** — teste explícito de arquitetura e job de CI dedicado à suíte sintética.
- **Aceite** — comprovar arquitetura e largura em execução, executar os vetores e detectar as três mutações separadamente.
- **Arquitetura** — sem mudança do protocolo ou das dependências Rust.
- **Reversão** — remover o job e o teste específico de arquitetura.

## Verificação local

Em contêiner Linux descartável, Rust 1.100.1 compilou o alvo `armv7-unknown-linux-gnueabihf`. QEMU 10.0.13 executou os sete testes, com `P474_RUNTIME arch=arm usize_bits=32`. O GCC cruzado foi 14.2.0. A primeira tentativa de link falhou pela ausência de `libc6-dev-armhf-cross`, incluído na segunda tentativa e no job.

O job registra versões dos pacotes e exige a marca de execução ARM32 no log. A instalação dos pacotes e a coleta das dependências ocorrem antes do teste Cargo offline. Nenhum candidato foi executado. A bancada P35 segue pendente.

[Documentação QEMU](https://www.qemu.org/docs/master/user/main.html) · [Ensaio P473](../analysis/A00-P473-REPLAY-CONFORMANCE-2026-12-15.md).

A [primeira execução da CI](https://github.com/Coding-BR/ideal-mesh/actions/runs/49628931210) instalou as ferramentas, mas a coleta restrita ao alvo omitiu `cpufeatures` necessário ao build offline. A coleta agora inclui o lockfile completo antes da execução offline.
