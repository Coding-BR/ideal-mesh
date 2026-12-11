# A00 — alcance de licenças em perfis (11/12/2026)

## Mudanças

- Criado `docs/analysis/A00-P5-LICENSE-PROFILE-REVIEW-2026-12-11.md` cruzando o CSV P4 com três grafos Cargo de dependências normais/de build.
- FIPS Linux padrão alcança `rustables`/`rustables-macros` GPL-3.0-or-later e `tun` WTFPL; Freenet Linux padrão alcança `freenet-crypto`, `freenet-macros`, `freenet-stdlib` e `pav_regression` com declarações LGPL. Perfil libp2p Noise+QUIC Linux não apresentou os grupos filtrados.
- README, matriz e histórico apontam para P5. Os pontos são evidência para revisão humana, não conclusão de compatibilidade ou incompatibilidade.

## Método e limites

- `cargo tree --locked` com `-e normal,build`, alvo Linux explícito e features descritas no relatório; sem build ou execução de dependência.
- Nenhum teste, fuzz, benchmark ou script foi executado. Não houve mudança de dependências, produção, lockfiles ou snapshots.
- A licença do Ideal Mesh segue indefinida; conteúdo de licença/avisos e a distribuição final não foram examinados.

Rollback: reverter o commit desta documentação.
