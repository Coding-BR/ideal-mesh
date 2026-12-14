# A00 P256 — comparação do crate directories-next no workspace

Data: 13/12/2026. Gate A00 permanece PENDENTE.

## Objetivo e escopo

Concluir a comparação estática da linha directories-next@2.0.0 apontada por P243. O commit VCS do archive é 1e1aae3136f09ae78495a806d3126a95ea0707dd. A raiz desse commit empacota dirs-next; o membro directories/ contém o pacote directories-next do archive. P256 compara os membros do archive com esse caminho, sem reconstruir ou executar o crate.

O archive local tem SHA-256 339ee130d97a610ea5a5872d2bbb130fdf68884ff09d3028b81bec8a1ac23bbc, igual ao checksum P219/P231. O campo git.sha1 em .cargo_vcs_info.json também corresponde ao commit pinado; o metadata não informa path_in_vcs.

## Método

Usei cargo package --list --no-verify --offline --manifest-path directories/Cargo.toml apenas para listar os arquivos que Cargo seleciona para o membro correto. O comando não gerou archive nem compilou o pacote. Os 11 membros de source do .crate foram comparados por OID Git com os blobs do commit no prefixo directories/; Cargo.toml.orig foi comparado com directories/Cargo.toml. O CSV registra cada par de OIDs: [CSV P256](sbom/A00-P256-DIRECTORIES-NEXT-WORKSPACE-SOURCE-COMPARISON-2026-12-13.csv).

Os outros dois membros do archive são .cargo_vcs_info.json e o Cargo.toml normalizado, artifacts gerados por Cargo. A listagem Cargo tem 14 entradas e o archive, 13. Depois de normalizar barras, a única entrada listada sem arquivo correspondente no archive é Cargo.lock, herdado da workspace; nenhum membro do archive falta na lista. Os 13 membros do tar são arquivos regulares sob o prefixo do pacote.

## Resultado

| Crate | Commit e caminho de pacote | SHA-256 do archive | Lista Cargo / archive | Source igual |
|---|---|---|---:|---:|
| directories-next@2.0.0 | [1e1aae3136f09ae78495a806d3126a95ea0707dd](https://github.com/xdg-rs/dirs/tree/1e1aae3136f09ae78495a806d3126a95ea0707dd/directories), directories/ | 339ee130d97a610ea5a5872d2bbb130fdf68884ff09d3028b81bec8a1ac23bbc | 14 / 13 | 11/11 OIDs |

O Cargo.toml.orig do archive coincide byte a byte com o manifest do membro e define directories-next@2.0.0. A raiz define dirs-next@2.0.0; isso explica por que buscar o nome esperado depois de empacotar a raiz não localiza directories-next-2.0.0.crate. O caminho directories/ é confirmado pelo próprio manifest original, pelo checksum/VCS do archive e pelas 11 comparações de blobs.

## Efeito sobre P243

P256 conclui a comparação corrigida de uma terceira linha P243. Somadas a P255, três das cinco ausências de artifact do P233 agora têm source e membership comparados pelo caminho correto. Permanecem sem comparação corrigida http@1.5.0 e reqwest@0.12.28; seus manifests pinados declaram outras versões. Os CSVs, diagnósticos e hashes históricos de P233/P243 permanecem preservados.

Este resultado não recria o processo de publicação, não prova a identidade do publicador, nem altera notas, seleção, arquitetura ou dependências. Nenhum build, teste, script ou código do candidato foi executado.
