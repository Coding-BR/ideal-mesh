# A00 P232 — disponibilidade dos pins de fonte upstream

Data: 13/12/2026. Estado: verificação pontual dos commits e caminhos declarados pelos nós P225.

## Objetivo

Verificar se os commits extraídos dos archives e agregados no P225 podem ser encontrados nos repositórios públicos declarados, e se o caminho do pacote está presente na árvore daquele commit. A checagem fecha a lacuna de disponibilidade indicada no P231; não autentica a publicação nem compara o conteúdo integral dos 650 archives com o upstream.

## Artefatos

- [CSV por purl, commit e caminho](sbom/A00-P232-UPSTREAM-PIN-AVAILABILITY-2026-12-13.csv) — 664 candidatos, incluindo os dois commits mantidos para `symlink@0.1.0`.
- [Resumo estruturado e hashes](sbom/A00-P232-UPSTREAM-PIN-AVAILABILITY-SUMMARY-2026-12-13.json).

## Método

Os candidatos foram derivados das 663 linhas P225, expandindo pins alternativos separados por `;`. O universo contém 657 candidatos GitHub e sete pins em Codeberg/GitLab.

Para GitHub, `Repository.object` foi consultado no commit informado e, quando aplicável, no caminho do pacote; a API documenta esse campo como leitura de objeto por expressão Git ([referência GraphQL](https://docs.github.com/en/graphql/reference/objects#repository)). Os 330 repositórios foram consultados, cobrindo 657 pares commit/caminho. Para os sete candidatos não hospedados no GitHub, `git fetch --depth=1` e `git cat-file` confirmaram o objeto commit e, nos dois pacotes em subdiretório, a árvore correspondente. Os três commits sem objeto na consulta GitHub também foram tentados por `git fetch` direto.

Quando `source_package_path` é a raiz, o CSV P232 deixa `package_path` vazio e registra a confirmação do objeto commit; isso não é uma verificação de arquivo filho. As URLs antigas de `spin-rs` e `directories-rs` foram seguidas para os repositórios atuais `zesterer/spin-rs` e `dirs-dev/directories-rs`.

## Resultado

| Fonte consultada | Candidatos | Commit encontrado | Caminho de pacote confirmado | Raiz de repositório confirmada |
|---|---:|---:|---:|---:|
| GitHub GraphQL | 657 | 654 | 318 | 336 |
| Codeberg/GitLab via Git | 7 | 7 | 2 | 5 |
| **Total** | **664** | **661** | **320** | **341** |

Três SHAs do GitHub não foram recuperáveis pela API nem por fetch direto na data desta rodada:

| Crate | Repositório declarado → consultado | SHA do archive/P225 | Resultado do fetch |
|---|---|---|---|
| `spin@0.9.9` | [`mvdnes/spin-rs`](https://github.com/mvdnes/spin-rs) → [`zesterer/spin-rs`](https://github.com/zesterer/spin-rs) | `d882207a7befa5dd74981306e9c2cc2c3ef21cd7` | `upload-pack: not our ref` |
| `rand_core@0.9.5` | [`rust-random/rand`](https://github.com/rust-random/rand) | `a34dab266970cd0986ecbefe6b5b7afa619234f4` | `upload-pack: not our ref` |
| `directories@6.0.0` | [`soc/directories-rs`](https://github.com/soc/directories-rs) → [`dirs-dev/directories-rs`](https://github.com/dirs-dev/directories-rs) | `7ff1b6d3222e752c76d0e9aa786b399f620320af` | objeto não recuperável após redirect |

O tag `0.9.5` do repositório `rand` foi observado em `3474ec047279e5de32676c50154ff7d76d12a94e`, distinto do SHA `.cargo_vcs_info.json` de `rand_core`. O tag é uma referência separada e não foi usado para substituir o pin do archive. Os três archives continuam com SHA-256 coincidente com P219/P231; esse checksum identifica os arquivos examinados, mas não prova equivalência com a árvore de fonte upstream.

## Limites e continuidade

“Não recuperável” descreve somente o estado consultado em 13/12/2026: não prova que um SHA nunca existiu, que houve adulteração ou que o crate publicado difere do repositório. Transferência, histórico reescrito ou remoção de objetos são explicações possíveis, sem evidência suficiente para escolher uma delas. A presença de commit e árvore valida disponibilidade e caminho; não compara os bytes de todos os arquivos do `.crate`, não autentica o publicador e não é revisão de segurança/licença.

Nenhum código de candidato foi executado; não houve build/teste, alteração de dependência, nota, seleção ou arquitetura. A00 permanece PENDENTE. A próxima lacuna é comparar conteúdo dos archives com blobs nos commits confirmados e investigar separadamente os três pins indisponíveis.
