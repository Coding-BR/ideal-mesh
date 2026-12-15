# Registro A00 P439 — fontes fixadas para mídia P35

Data: 15/12/2026.

- **Objetivo:** preparar cópias de arquivo das fontes nos commits P292 para futura mídia offline P427.
- **Escopo:** buscar objetos Git públicos em repositórios bare privados, verificar o commit e a árvore, gerar arquivos tar e registrar hashes e gitlinks. Não executar scripts, builds ou testes dos candidatos.
- **Riscos:** arquivos Git podem omitir submódulos e entradas marcadas `export-ignore`. Um tar isolado não preserva `.git`, necessário a alguns builds. Proveniência e completude da mídia exigem verificação adicional.
- **Interfaces:** evidência documental P439 e arquivos privados fora do repositório. Sem alteração de host, rede de bancada, dependências ou protocolo.
- **Aceite:** registrar commit e árvore verificados para cada fonte obtida, SHA-256 e tamanho dos arquivos, submódulos identificados e lacunas. Preservar P35 e A00 pendentes.
- **Arquitetura:** sem mudança de arquitetura ou snapshots.

## Resultado

Os três commits foram obtidos em repositórios bare privados. `git fsck --strict`, cabeçalhos dos tars, nomes e conteúdo dos 2.718 blobs Git foram verificados sem divergências. Os inventários P438 dos três arquivos passaram. [Evidência P439](../analysis/A00-P439-PINNED-SOURCE-MEDIA-2026-12-15.md).

Os arquivos permanecem fora do repositório público. A mídia não inclui cache Cargo, toolchains ou bibliotecas do sistema. Nenhum candidato foi executado e P35 segue sem aceite.
