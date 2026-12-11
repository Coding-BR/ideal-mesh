# A00 P7 — inventário de nomes de arquivos de licença nas fontes Cargo

Data: 11/12/2026
Estado: varredura nominal das fontes registry do P4 concluída; revisão do conteúdo e gate A00 pendentes.

## Escopo e método

Usei os 2.017 registros do metadata all-features do P4. Para cada versão única de crate crates.io, procurei recursivamente, na fonte extraída exata do cache Cargo, nomes de arquivo contendo `license`/`licence`, `copying`, `copyright`, `notice`, `unlicense` ou `patent` (sem distinção entre maiúsculas e minúsculas). A varredura não seguiu links simbólicos e ignorou diretórios `.git` e `target`. O CSV mantém uma linha por registro original do P4, inclusive repetições entre candidatos; lista os caminhos relativos encontrados e marca os membros locais de workspace como não escaneados.

| Candidato no P4 | Referências crates.io | Versões únicas de crate | Com nome correspondente | Sem nome correspondente |
|---|---:|---:|---:|---:|
| FIPS v0.5.3 | 448 | 448 | 423 | 25 |
| Freenet core v0.2.176 | 858 | 858 | 788 | 70 |
| rust-libp2p v0.57.1 | 623 | 623 | 593 | 30 |
| **Total de referências** | **1.929** | — | — | — |

Após deduplicar as referências dos três candidatos, há 1.354 versões crates.io distintas: todas estavam disponíveis na fonte extraída do cache; 1.250 têm ao menos um nome correspondente e 104 não têm nenhum. As contagens por candidato não são somáveis como versões únicas globais, pois uma mesma versão pode aparecer em mais de um grafo. As outras 88 linhas do P4 são membros locais de workspaces e estão marcadas `workspace_source_not_scanned`; esta varredura cobriu apenas os pacotes publicados no registry.

O [CSV P7](A00-P7-LICENSE-FILES-2026-12-11.csv) contém, por linha P4, a declaração de licença já inventariada, o estado da varredura e os caminhos com nomes correspondentes. Nenhum pacote crates.io com o campo `license-file` presente ficou sem nome correspondente nesta busca; não conferi se o caminho declarado coincide com o encontrado.

## Interpretação e limites

Correspondência por nome não confirma que o arquivo contenha um texto de licença, esteja completo, seja aplicável ao pacote inteiro ou satisfaça obrigações de distribuição. Um resultado sem correspondência significa apenas que a busca não encontrou os termos definidos no nome dos arquivos da fonte extraída; não invalida a expressão `license` do manifest, não exclui avisos em outros formatos e não constitui ausência jurídica de licença. A busca recursiva também pode achar material em exemplos, fixtures ou subdiretórios que não sejam distribuídos como licença principal.

Não li o conteúdo desses arquivos, não percorri headers de código nem validei conteúdo embarcado, arquivos gerados, alvos ou pacotes locais de workspace. A licença do Ideal Mesh continua indefinida; compatibilidade e obrigações de distribuição exigem escopo de entrega e revisão humana. Este inventário não é parecer jurídico.

Nenhum código ou dependência foi importado/atualizado no Ideal Mesh. Nenhum build, teste ou executável upstream foi rodado. A matriz continua N/D, nenhum candidato foi aprovado e o gate A00 permanece pendente.
