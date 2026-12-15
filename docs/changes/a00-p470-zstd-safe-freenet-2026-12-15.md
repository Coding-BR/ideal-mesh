# A00 P470 — triagem de `zstd-safe` no Freenet

- **Objetivo** — qualificar os 12 avisos de P467 para `zstd-safe` 7.2.4 no perfil Freenet.
- **Escopo** — leitura do pin Freenet, das fontes dos crates e das condições descritas pelo RustSec.
- **Riscos** — a análise estática não comprova exposição nem ausência de falhas. Features e flags externas podem alterar o build.
- **Interfaces** — documentação de auditoria. Sem mudanças de dependências ou arquitetura.
- **Aceite** — conferir hashes dos crates, mapear cada aviso ao caminho observado e registrar testes pendentes.
- **Reversão** — remover o relatório e suas referências.

## Verificação

Os SHA-256 dos dois archives coincidiram com P217. Cinco arquivos foram comparados aos membros dos archives. O checkout Freenet permaneceu limpo no commit fixado. A análise cobre chamadas e features observadas. Testes dinâmicos dos frames e da instrumentação aguardam o laboratório P35. [Análise](../analysis/A00-P470-ZSTD-SAFE-FREENET-REACHABILITY-2026-12-15.md).
