# A00 P216 — comparação do grafo SBOM Freenet

- **Objetivo e escopo:** comparar a árvore Cargo de `freenet@0.2.177` no perfil padrão Linux com o SBOM P25 de `v0.2.176`.
- **Mudança:** criado [A00-P216](../analysis/A00-P216-FREENET-SBOM-GRAPH-RECHECK-2026-12-13.md). Os 405 componentes externos, 1.172 arestas e 93 dependências diretas coincidem; as declarações Cargo dos componentes também coincidem. O lockfile muda somente as versões de `fdev` e da raiz `freenet`, sendo que `fdev` não está nesse grafo.
- **Correção:** P215 segue correto ao apontar raiz/metadados de release antigos, mas sua afirmação de que o grafo P25 não descreve `v0.2.177` foi supersedida. O arquivo P25 continua sem raiz, commit e hash de lockfile atuais.
- **Limite:** `cargo tree` e `cargo metadata` foram usados offline/locked; não houve build, testes ou execução do candidato. A comparação foi feita com parser PowerShell temporário; não foi emitido nem validado um SBOM novo. O hash de P25 reproduz com CRLF em checkout Windows e varia em relação ao blob LF do Git.
- **Decisão:** nenhuma nota, seleção ou adoção muda. Gate A00 pendente.
- **Arquivos/índices:** P216, esta alteração, atualizações de P215/P25, `CHANGELOG.md`, `README.md`, `docs/audit/ETAPA-00.md`, `docs/audit/CANDIDATOS.md`, `docs/audit/FICHA-FREENET.md` e `docs/audit/MATRIZ.md`.
