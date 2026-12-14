# A00 P254 — comparação de `directories@6.0.0` com o upstream migrado

Data: 13/12/2026. Gate A00 permanece PENDENTE.

## Objetivo e escopo

Investigar se o upstream público migrado fornece evidência adicional para o archive `directories@6.0.0`, cujo SHA de `.cargo_vcs_info.json` não foi recuperado em P248. A comparação é com o `main` atual do Codeberg, não com o commit pinado nem com uma tag de release.

Escopo: consultar refs/APIs públicas, conferir o `.crate` local cujo SHA-256 já consta em P219/P231, extrair somente seus arquivos regulares em diretório temporário e comparar OIDs de blobs. Nenhum script, build ou código do crate foi executado. Critério de aceite: reportar membros e conteúdo comparados, manter separada a identidade do pin original e não promover equivalência ou substituto sem evidência.

## Disponibilidade do pin e refs

O metadata do archive registra SHA `7ff1b6d3222e752c76d0e9aa786b399f620320af`, com `path_in_vcs` vazio. O SHA-256 do `.crate` local foi recalculado como `16f5094c54661b38d03bd7e50df373292118db60b585c08a411c6d840017fe7d`, igual a P219/P231.

A conta [dirs-dev no GitHub informa a migração para Codeberg](https://github.com/dirs-dev/directories-rs) e o repositório GitHub está arquivado. Em 13/12/2026, a [API GitHub para o SHA](https://api.github.com/repos/dirs-dev/directories-rs/commits/7ff1b6d3222e752c76d0e9aa786b399f620320af) respondeu `422 No commit found for SHA`; a [referência `6.0.0`](https://api.github.com/repos/dirs-dev/directories-rs/git/ref/tags/6.0.0) respondeu `404`, e a [lista de tags GitHub](https://api.github.com/repos/dirs-dev/directories-rs/tags?per_page=100) estava vazia. A [API Codeberg para o SHA](https://codeberg.org/api/v1/repos/dirs/directories-rs/git/commits/7ff1b6d3222e752c76d0e9aa786b399f620320af) respondeu `404` e a [lista de tags Codeberg](https://codeberg.org/api/v1/repos/dirs/directories-rs/tags) estava vazia. Nenhum dos dois remotes retornou refs de tag em `git ls-remote --tags --refs`.

O Codeberg tem `main` em [`1f285d9114176e7be8b85b354e3bfde7c3e6356e`](https://codeberg.org/dirs/directories-rs/commit/1f285d9114176e7be8b85b354e3bfde7c3e6356e), confirmado pela API e por checkout raso sem tags. O commit, datado de 20/03/2026, chama-se “Update README.md” e atualiza a documentação para refletir a versão 6.0 e os links do Codeberg. A [API do crates.io](https://crates.io/api/v1/crates/directories/6.0.0) registra a publicação do `6.0.0` em 12/01/2025, com o mesmo checksum do archive local. Portanto esse `main` é posterior ao crate; não é o SHA do archive nem uma tag de release.

## Método de comparação

O tar do crate contém 15 membros; a listagem confirma que são arquivos regulares sob `directories-6.0.0/`, sem links simbólicos ou caminhos fora desse prefixo. Seguindo a separação de metadata/artifacts Cargo usada em P231/P233, excluí `.cargo_vcs_info.json`, `Cargo.lock`, `Cargo.toml` normalizado e `Cargo.toml.orig` do conjunto principal. Os 11 membros restantes foram comparados por OID Git calculado sobre os bytes extraídos contra o blob do caminho no commit Codeberg. Isso evita que conversão LF/CRLF do checkout Windows altere o resultado.

O CSV registra os OIDs e o resultado por caminho: [comparação P254](sbom/A00-P254-DIRECTORIES-6.0.0-MIGRATED-HEAD-CONTENT-COMPARISON-2026-12-13.csv).

## Resultado

- Os 11 caminhos do archive existem no commit Codeberg; nenhum caminho comparável está ausente.
- Dez OIDs de blob coincidem exatamente: workflow CI, `.gitignore`, benchmark, dois textos de licença e cinco arquivos `src/`.
- O único membro comparável divergente é `README.md`. As diferenças observadas são migração de URLs GitHub para Codeberg (dirs-rs, directories-jvm e issue 62) e atualização do exemplo `directories = "5.0"` para `"6.0"`.
- Separadamente, `Cargo.toml.orig` do archive difere do `Cargo.toml` atual somente na URL `github.com/soc/directories-rs` versus `codeberg.org/dirs/directories-rs`. O `Cargo.toml` do archive é o manifest normalizado pelo Cargo e não foi tratado como arquivo-fonte original.

## Conclusão e limites

O branch migrado corrobora fortemente que o código, benchmark, workflow e textos de licença do crate correspondem aos arquivos mantidos no upstream atual; a diferença documental é compatível com a migração e a atualização de versão registrada no commit. Isso não prova que o commit Codeberg seja ancestral ou equivalente à árvore `7ff1b6d`, não recupera o objeto original, não autentica a publicação e não substitui atestado do publicador. O exato pin continua sem recuperação, e P233 permanece com `source-unavailable`; nenhum substituto foi selecionado.

P248 e os CSVs P219/P231/P232/P233 foram preservados. Sem mudança de dependência, nota, seleção, ADR, requisito, arquitetura ou snapshot. Nenhum código candidato, build ou teste foi executado.
