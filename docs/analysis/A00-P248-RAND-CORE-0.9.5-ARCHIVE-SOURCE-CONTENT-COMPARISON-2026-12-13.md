# A00 P248 — comparação estática de `rand_core@0.9.5`

Data: 13/12/2026. Estado: o SHA exato de `rand_core@0.9.5` foi recuperado no repositório próprio do projeto; os 11 membros source do archive coincidem com a árvore fixada. `directories@6.0.0` permanece sem recuperação.

## Objetivo e método

Reexaminar o pin `a34dab266970cd0986ecbefe6b5b7afa619234f4` do `.cargo_vcs_info.json`, conferido em P231. P232 o consultou no workspace `rust-random/rand`, onde não estava disponível. O próprio projeto anuncia que o código foi movido para o repositório [rust-random/rand_core](https://github.com/rust-random/rand_core); nessa localização o fetch raso do SHA exato teve sucesso. O commit recuperado tem subject `Prepare 0.9.5: fix usage of doc_cfg (#48)` e `Cargo.toml` declara `rand_core@0.9.5`. [Registro da migração e release](https://github.com/rust-random/rand_core/releases) · [commit fixado](https://github.com/rust-random/rand_core/commit/a34dab266970cd0986ecbefe6b5b7afa619234f4).

O archive local foi conferido com o SHA-256 P219/P231. Os caminhos no tar foram validados sob o prefixo do crate e, para cada membro source, o OID blob do arquivo extraído foi comparado ao blob no commit. `Cargo.toml.orig` corresponde a `Cargo.toml` do source. `Cargo.toml`, `Cargo.lock` e `.cargo_vcs_info.json` foram excluídos da comparação de source por serem artifacts Cargo; o metadata VCS do archive já corresponde ao pin em P231.

Não houve `cargo package`, build, teste ou execução de código. A operação foi inspeção estática do archive e da árvore Git.

## Resultado

| Medida | Resultado |
| --- | ---: |
| SHA-256 do `.crate` (igual a P219/P231) | `76afc826de14238e6e8c374ddcc1fa19e374fd8dd986b0d2af0d02377261d83c` |
| Membros listados no `.crate` | 14 |
| Arquivos source comparados | 11/11, todos com OID blob igual |
| Diferenças de bytes / caminhos source não correspondidos | 0 / 0 |

Após a normalização Cargo descrita acima, todos os membros source do archive correspondem ao commit e não há caminho source adicional em nenhum dos lados. O commit tem `Cargo.lock` rastreado, mas esse arquivo está na classe gerada/excluída pelo comparador P233 e não foi avaliado por conteúdo nesta rodada.

## Busca alternativa de `directories`

O perfil do projeto `dirs-dev` aponta o upstream atual para [dirs/directories-rs no Codeberg](https://codeberg.org/dirs/directories-rs), após os redirects observados por P232. Fetch direto do SHA original `7ff1b6d3222e752c76d0e9aa786b399f620320af` continuou retornando `not our ref` nessa origem, no URL GitHub legado e no GitHub atual. Também foram enumeradas e consultadas por fetch exato as 39 forks públicas listadas pela API do GitHub e a única fork listada pela API do Codeberg; nenhuma forneceu o objeto. GitHub Commit Search não retornou resultado. Não foi selecionado tag ou commit substituto.

## Conclusão e limites

Para `rand_core@0.9.5`, o pin foi recuperado no repositório atual do projeto, e os membros source do `.crate` correspondem aos do commit por caminho e conteúdo. O status do comando P233 continua preservado como resultado histórico; P248 complementa sua comparação sem repetir o empacotamento.

O pin de `directories@6.0.0` segue sem objeto recuperável nas origens e forks consultados. Isso não prova inexistência histórica ou adulteração. A busca não cobriu todo espelho privado ou backup.

P219/P231/P232/P233 e seus CSVs/hashes permanecem inalterados. Sem mudança de dependência, seleção, snapshot ou arquitetura. Nenhum teste, build, script do projeto ou código de candidato foi executado. Notas N/D e Gate A00 PENDENTE.
