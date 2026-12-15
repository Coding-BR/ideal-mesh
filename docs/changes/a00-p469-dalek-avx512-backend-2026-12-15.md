# A00 P469 — condição AVX-512 de `curve25519-dalek`

- **Objetivo** — qualificar a correspondência P467 de RUSTSEC-2026-0620 em Freenet e rust-libp2p.
- **Escopo** — leitura estática de `curve25519-dalek` 4.1.3 e 5.0.0, dos consumidores fixados e das regras de seleção de backend.
- **Riscos** — flags externas, compilador e CPU reais podem alterar a seleção. O advisory não demonstra impacto nos candidatos.
- **Interfaces** — documentação de auditoria, sem alteração de dependências, chaves ou criptografia.
- **Aceite** — conferir archives e fontes com P217/P218, distinguir seleção por versão e registrar verificações de execução pendentes.
- **Reversão** — remover o relatório e suas referências.

## Verificação

Os hashes dos três archives coincidiram com os SBOMs. Foram comparados os arquivos de seleção de backend e verificação de assinatura. A consulta `rustc --print cfg` para o alvo Linux x86_64 usou Rust 1.95.0 e mostrou as features padrão. Os checkouts dos consumidores permaneceram sem alterações. Nenhum candidato foi executado. [Análise](../analysis/A00-P469-DALEK-AVX512-BACKEND-QUALIFICATION-2026-12-15.md).
