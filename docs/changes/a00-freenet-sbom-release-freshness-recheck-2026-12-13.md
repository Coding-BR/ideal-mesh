# A00 P215 — atualidade do SBOM Freenet

- **Objetivo e escopo:** reconciliar o SBOM Freenet em P25 com a release oficial mais recente observada, usando o JSON existente, a página de release e a referência da tag Git.
- **Mudança:** criado o relatório [A00-P215](../analysis/A00-P215-FREENET-SBOM-RELEASE-FRESHNESS-RECHECK-2026-12-13.md). P25 representa `v0.2.176` (`b1676a8`), enquanto `v0.2.177` está marcada `Latest` e aponta para `725d894a`. Os totais P25 não caracterizam a release atual; não foi demonstrada diferença concreta no grafo, pois a coleta de `v0.2.177` continua pendente.
- **Limite:** não foi criado SBOM novo; P25 usa gerador temporário não versionado e schema sem validação independente. Sem clone da nova tag, build, teste ou execução upstream.
- **Decisão:** evidência P25 permanece histórica e parcial; nenhuma nota ou adoção muda. Gate A00 pendente.
- **Arquivos/índices:** relatório P215, este registro, `CHANGELOG.md`, `README.md`, `docs/audit/ETAPA-00.md`, `docs/audit/CANDIDATOS.md`, `docs/audit/FICHA-FREENET.md` e `docs/audit/MATRIZ.md`.
- **Atualização posterior:** P216 confirmou que o grafo externo do perfil Linux padrão é idêntico em `v0.2.176` e `v0.2.177`; a diferença fica na raiz e nos metadados do lockfile. A conclusão de P215 sobre o grafo foi corrigida em P216.
