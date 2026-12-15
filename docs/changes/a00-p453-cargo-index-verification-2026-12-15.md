# Registro A00 P453 — verificação do índice Cargo

Data: 15/12/2026.

- **Objetivo:** conferir as entradas selecionadas dos índices sparse P441 contra os locks fixados.
- **Escopo:** adicionar `bundle index-verify MEDIA LOCK`, validar a estrutura do cache suportado, nomes, versões, checksums e configuração crates.io.
- **Riscos:** o formato interno do cache pode mudar entre versões do Cargo. Checksums no lock não autenticam os metadados de dependências do índice. A origem e a compatibilidade exigem verificação própria.
- **Interfaces:** CLI e relatório JSON do observador Rust. Sem execução de candidatos.
- **Aceite:** testes sintéticos positivos e negativos e conferência das três mídias privadas.
- **Arquitetura:** alteração restrita à ferramenta de governança.

## Resultado

As três mídias privadas passaram na conferência de 1.709 arquivos de índice e 1.929 versões selecionadas. Não houve arquivos ou versões ausentes nem checksums divergentes. A configuração e os locks coincidiram. Veja a [evidência](../analysis/A00-P453-CARGO-INDEX-VERIFIER-2026-12-15.md). A resolução offline e o aceite P35 continuam pendentes.
