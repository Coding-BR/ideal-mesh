# A00 P259 — comparação dos archives afetados por lock e resolver yanked

Data: 13/12/2026. Gate A00 permanece PENDENTE.

## Objetivo e método

Concluir a análise estática das cinco falhas de processo P233 reexaminadas em P245: base256emoji@1.0.2, base45@3.2.0, hex-conservative@0.2.2, serde@1.0.229 e serde_core@1.0.229. Os checksums SHA-256 locais conferem com P219/P231; commits e subpaths vêm dos pins P231, exceto hex-conservative, cujo pin é o commit do release tag registrado em P231.

Usei cargo package --list --no-verify com --package explícito para listar os arquivos do alvo, sem gerar .crate nem compilar. Nas tentativas de base256emoji e base45, Cargo havia atualizado o lock no checkout temporário; --allow-dirty permitiu somente a listagem. As fontes foram comparadas por OID Git aos manifests e arquivos fixados. Para serde, a comparação segue symlinks do workspace: serde/src/core aponta para serde_core/src, e README/licenças/crates-io.md apontam para a raiz do repositório. Assim, o archive expandido é comparado aos blobs reais que originam esses links.

## Source e membership

| Crate | Archive / lista Cargo | Source blobs iguais | Diferenças da lista Cargo |
|---|---:|---:|---|
| base256emoji@1.0.2 | 7 / 8 | 5/5 | Cargo.lock listado, não empacotado |
| base45@3.2.0 | 16 / 16 | 13/13 | nenhuma |
| hex-conservative@0.2.2 | 21 / 25 | 19/19 | lista inclui .cargo_vcs_info.json, .gitignore e dois workflows .github ausentes do archive |
| serde@1.0.229 | 33 / 33 | 30/30 | nenhuma |
| serde_core@1.0.229 | 27 / 27 | 24/24 | nenhuma |

No total, os 91 membros de source comparados coincidem por OID com os commits/prefixos corretos, inclusive Cargo.toml.orig. Nenhum arquivo source do archive difere dos blobs pinados ou carece de origem depois de resolver os symlinks. No caso de hex-conservative, a diferença entre a listagem atual e o archive é preservada: nenhum membro do archive falta na lista, mas há quatro itens listados a mais. A listagem atual não é tratada como reprodução do archive histórico.

O CSV registra os OIDs por arquivo e os locks separadamente: [CSV P259](sbom/A00-P259-LOCK-YANKED-ARCHIVE-SOURCE-COMPARISON-2026-12-13.csv).

## Cargo.lock e falhas P233

- base256emoji: o commit contém Cargo.lock com o pacote raiz em 1.0.0, embora Cargo.toml declare 1.0.2; o archive não inclui Cargo.lock.
- base45: o lock do commit registra 3.1.0, o lock do archive registra 3.2.0, e .cargo_vcs_info.json marca dirty=true.
- hex-conservative: o archive contém Cargo.lock selecionando core2@0.3.3; o commit pinado não contém lockfile.
- serde: o lock do archive fixa serde_core e serde_derive@1.0.229; o commit pinado não contém Cargo.lock.
- serde_core: o lock do archive fixa serde_derive@1.0.229; o commit pinado não contém Cargo.lock.

Os locks dos archives ajudam a explicar os erros de resolver yanked vistos por P245, enquanto o source pin não os preservava como lock ativo. Para base256emoji/base45, os locks de source desatualizados são compatíveis com as recusas de P233. Essa evidência não demonstra a sequência histórica do publicador. Os OIDs dos cinco locks constam no CSV.

## Resultado e limites

P259 completa comparações estáticas de source para as cinco linhas de P245. Junto a P257/P258, todas as 13 falhas de processo/membership P233 agora têm análise de conteúdo ou seleção por package. Isso não reproduz o processo de publicação nem declara os archives integralmente recriados; os status, hashes e CSVs históricos P233/P245 continuam preservados.

Nenhuma dependência, nota, seleção, arquitetura ou snapshot mudou. Nenhum teste, build, script ou código de candidato foi executado.
