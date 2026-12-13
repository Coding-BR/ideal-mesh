# A00 P215 — atualidade do SBOM Freenet

Data: 13/12/2026.

## Objetivo e escopo

Conferir se o snapshot Freenet de P25 representa a release atual observada e registrar o que seus números ainda permitem concluir. A leitura foi limitada ao JSON já versionado, ao registro P25, à referência Git da tag upstream e à página oficial de release. Não clonei a tag atual, não calculei um novo grafo e não gerei outro SBOM.

## Evidência de versão

- O SBOM P25 tem raiz `freenet@0.2.176`, commit `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`, alvo Cargo `x86_64-unknown-linux-gnu`, 406 nós incluindo raiz e 1.172 arestas `normal,build`. O comando foi coletado no host Windows; trata-se de compilação cruzada, não do grafo Linux nativo. O SHA-256 do `Cargo.lock` fixado em P25 é `1c5d4e44ad640fc1964bc5cd96d536c31aaaab3e90a7b051c4388b1e589cf2e0`.
- Em 13/12/2026, a página oficial do GitHub marca `v0.2.177` como `Latest`, publicada em 12/12, e mostra o commit `725d894a545d5c80abed12f53253413d800f336f`. [Release oficial v0.2.177](https://github.com/freenet/freenet-core/releases/tag/v0.2.177).
- A consulta read-only `git ls-remote --tags https://github.com/freenet/freenet-core.git "refs/tags/v0.2.177" "refs/tags/v0.2.177^{}"` retornou a tag anotada `2e87dea87adbaba234f5c6a9ea64199a98fd69ad` e o commit descascado `725d894a545d5c80abed12f53253413d800f336f`, coerente com a página da release.

## Conclusão e limites

O snapshot P25 continua válido como evidência histórica do commit `v0.2.176`, mas está uma release atrás da versão oficial mais recente observada. Portanto, seus totais, grafo e declarações Cargo não descrevem o perfil de dependências de `v0.2.177`. Esta checagem não demonstra que as dependências mudaram entre as duas releases; a árvore e o lockfile de `v0.2.177` não foram coletados nesta rodada.

O gerador temporário de P25 não está versionado e o schema CycloneDX não recebeu validação independente. Não foi produzido um SBOM atualizado nem feita revisão jurídica das licenças. Próxima etapa: tornar a geração auditável e repetível, coletar o perfil Linux padrão no commit `725d894a…`, comparar lockfile e grafo com P25 e validar o documento com ferramenta independente. Depois disso, ainda será necessário decidir os demais perfis, alvos e artefatos a cobrir.

Nenhuma nota, seleção, adoção ou arquitetura muda. Sem build, teste ou execução de código upstream; Gate A00 permanece PENDENTE.

## Atualização P216 — 13/12/2026

P216 coletou o grafo do `freenet@0.2.177` offline/locked e o comparou ao JSON existente. Os 405 componentes externos, 1.172 arestas e 93 dependências diretas são idênticos para o mesmo host Windows e alvo Linux; a conclusão vale para a compilação cruzada P25/P216, não para um build Linux nativo. A raiz, o commit e o hash de lockfile do artefato P25 continuam antigos; nenhum SBOM novo foi emitido na rodada P216. [Detalhes P216](A00-P216-FREENET-SBOM-GRAPH-RECHECK-2026-12-13.md).

## Atualização P217 — 13/12/2026

P217 gerou e validou independentemente um novo CycloneDX 1.6 para `freenet@0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`, em host e alvo Linux. O grafo nativo contém 403 nós incluindo raiz, 1.169 arestas e 92 dependências diretas. O gerador Rust é versionado e duas emissões foram idênticas byte a byte. P216 não foi invalidado: seus totais correspondem ao host Windows e alvo Linux, devido a três dependências de build específicas do host. [Detalhes P217](A00-P217-FREENET-NATIVE-LINUX-SBOM-REPRODUCIBLE-2026-12-13.md).
