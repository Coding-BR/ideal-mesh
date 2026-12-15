# Registro A00 P452 — verificação do cache Cargo

Data: 15/12/2026.

- **Objetivo:** conferir os archives `.crate` da mídia P448/P449 diretamente contra um `Cargo.lock` de referência.
- **Escopo:** adicionar `bundle cargo-verify MEDIA LOCK`, validar os checksums de registry crates.io, detectar arquivos ausentes, extras e alterados e comparar o lock embarcado com a referência.
- **Riscos:** fontes Git e registries alternativos exigem tratamento próprio. A verificação não autentica o lock, os índices Cargo ou a execução offline. A árvore deve permanecer estável durante a leitura.
- **Interfaces:** CLI e relatório JSON do observador Rust, com dependência de parsing TOML avaliada separadamente. Sem execução de código dos candidatos.
- **Aceite:** testes positivos e negativos, rejeição de fontes não suportadas e conferência das três mídias privadas.
- **Arquitetura:** alteração restrita à ferramenta de governança, sem mudança de arquitetura ou snapshots.

## Resultado

A conferência privada validou 448 archives FIPS, 858 Freenet e 623 rust-libp2p, sem arquivos ausentes, extras ou alterados. Os três locks coincidiram com as referências. Veja a [evidência](../analysis/A00-P452-CARGO-CACHE-VERIFIER-2026-12-15.md) e a [revisão da dependência](../analysis/A00-P452-TOML-DEPENDENCY-REVIEW-2026-12-15.md). A execução offline e o aceite P35 continuam pendentes.
