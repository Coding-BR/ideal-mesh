# Registro A00 P441 — índice Cargo local

Data: 15/12/2026.

- **Objetivo:** preparar os registros locais do índice Cargo para os locks P440.
- **Escopo:** conferir nome, versão e checksum de cada entrada no cache de índice crates.io e copiar os arquivos correspondentes para a mídia privada. Preservar a configuração de índice observada.
- **Riscos:** o formato de cache é interno ao Cargo. O checksum corresponde ao archive, mas não autentica os demais metadados do índice. A compatibilidade com a toolchain exige validação posterior.
- **Interfaces:** mídia privada P439/P440 e inventário P438. Nenhum comando dos candidatos é executado.
- **Aceite:** registrar cobertura por lock, entradas ausentes ou divergentes e hashes dos inventários atualizados. Manter a origem do índice e o teste offline como verificações independentes.
- **Arquitetura:** sem mudança de arquitetura ou snapshots. P35 permanece pendente.

## Resultado

Foram conferidas as 448 entradas FIPS, 858 Freenet e 623 rust-libp2p. Os 409, 737 e 563 arquivos de índice distintos foram copiados e comparados por SHA-256, junto à configuração local do registry. Os inventários P438 passaram nos três diretórios. [Evidência](../analysis/A00-P441-CARGO-INDEX-STAGING-2026-12-15.md).

A primeira leitura encontrou chaves JSON que diferem apenas em maiúsculas. A leitura foi repetida com suporte a essas chaves e concluiu sem divergências. Nenhum candidato foi executado.
