# A00 — comparação de patches upstream (11/12/2026)

## Mudanças

- Criado `docs/analysis/A00-P3-UPSTREAM-FIX-REVIEW-2026-12-11.md` com a mudança corretiva de rustls 0.23.46 para RUSTSEC-2026-0349 e snow 0.10.2 para RUSTSEC-2026-0626.
- A comparação confirma o caminho potencial de Rustls no QUIC e reduz a hipótese de alcance do efeito específico de rollback do Snow: o adaptador libp2p encerra e descarta o estado após erro de leitura, sem retry observado.
- README, matriz e histórico apontam para P3. Nenhuma dependência, lockfile, código de produção ou snapshot foi alterado; nenhuma nota ou decisão foi atribuída.

## Método e limites

- Leitura dos advisories RustSec e dos patches upstream vinculados, sem executar seus testes.
- Nenhum build, teste, fuzz, benchmark ou tráfego de rede local foi executado.
- Continua pendente validar compatibilidade e a composição real de peers/alvos; não se recomenda bump automático nesta etapa.

Rollback: reverter o commit desta documentação.
