# G0 P464 — verificação local offline do workspace

- **Objetivo** — documentar uma forma reproduzível de executar os testes próprios em Linux quando o linker Windows não está disponível.
- **Escopo** — instruções de contribuição para uma imagem Rust já disponível e cache Cargo previamente preparado. Sem execução de candidatos ou alteração de máquinas.
- **Riscos** — a imagem e o cache precisam ter origem confiável. O cache montado pode conter pacotes privados. O contêiner compartilha o kernel do host Docker e não comprova o isolamento físico P35.
- **Interfaces** — comandos locais de Docker e Cargo, sem alteração de código ou schemas.
- **Aceite** — executar os testes do workspace com Rust 1.100.1, `--locked --offline`, rede desativada, fontes somente para leitura e recursos temporários descartáveis.
- **Arquitetura** — sem mudança de arquitetura. A00, P35, G1 e P408 permanecem pendentes.
- **Reversão** — remover as instruções adicionadas a CONTRIBUTING e este registro.

## Verificação

Os testes do workspace passaram em um contêiner Linux local com Rust 1.100.1 e cache Cargo somente para leitura. Os testes de namespaces e contêineres marcados como ignorados não foram executados nessa rodada. O formatador do host Windows passou. A tentativa de testes nativos Windows falhou pela ausência do linker MSVC no PATH. A imagem Linux local não tinha `cargo-fmt`, portanto a formatação foi verificada no host. A CI continua responsável pelos ensaios sintéticos específicos de Linux.
