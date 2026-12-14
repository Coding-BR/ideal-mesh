# A00 P246 — recuperação de pins em remotes alternativos

Data: 13/12/2026. Estado: o SHA de `spin@0.9.9` foi recuperado no Codeberg; os SHAs de `rand_core@0.9.5` e `directories@6.0.0` continuam indisponíveis nos remotes consultados. Nenhum archive foi promovido a equivalente.

## Objetivo e escopo

Reexaminar os três pins que P232 não recuperou no GitHub, procurando cópias públicas do objeto exato. O SHA declarado no `.cargo_vcs_info.json` e conferido por P231 é a identidade do pin; tag, commit de release ou versão parecida não pode substituí-lo.

## Método

Foram relidas as linhas P231/P232, consultados os endpoints REST de commit e de busca de commits do GitHub, e tentado `git fetch --depth=1` do SHA completo nos remotes abaixo. Para o objeto encontrado, foram verificados o OID do commit, sua árvore de raiz e o manifesto `Cargo.toml`. A referência do projeto spin no GitHub informa que o upstream foi movido ao Codeberg; o repositório GitHub está arquivado. [Repositório arquivado e aviso de migração](https://github.com/zesterer/spin-rs) · [versão spin 0.9.9 no docs.rs](https://docs.rs/crate/spin/0.9.9).

Nenhum comando Cargo, build, teste, script ou código de candidato foi executado. Esta etapa trata de disponibilidade do objeto e identidade do pacote, não compara os membros do `.crate` com os blobs da árvore.

## Resultados

| Crate | Pin do archive P231 | Consultas adicionais | Resultado |
| --- | --- | --- | --- |
| `spin@0.9.9` | `d882207a7befa5dd74981306e9c2cc2c3ef21cd7`; SHA-256 do `.crate`: `3763264f6b73151db08c50ff20d7d8a0b8796e021cdea7ceedad07b80155fa0e` | GitHub Commit Search: zero resultados. `git fetch --depth=1` no [upstream atual do Codeberg](https://codeberg.org/zesterer/spin/commit/d882207a7befa5dd74981306e9c2cc2c3ef21cd7): sucesso. | O OID obtido coincide exatamente com o pin. A árvore contém `Cargo.toml` na raiz, cujo pacote declara `name = "spin"` e `version = "0.9.9"`. Confirma disponibilidade do pin e identidade do manifesto, não equivalência integral do archive. |
| `rand_core@0.9.5` | `a34dab266970cd0986ecbefe6b5b7afa619234f4`; SHA-256 do `.crate`: `76afc826de14238e6e8c374ddcc1fa19e374fd8dd986b0d2af0d02377261d83c` | GitHub Commit Search: zero resultados. REST de commit e fetch direto no repositório `rust-random/rand`: não localizaram o objeto. | Pin permanece sem recuperação. A tag `0.9.5` mencionada em P232 aponta a outro SHA e não foi usada como substituta. O changelog da versão confirma a identidade/data do release, mas não identifica o pin faltante. [Changelog do archive no docs.rs](https://docs.rs/crate/rand_core/0.9.5/source/CHANGELOG.md). |
| `directories@6.0.0` | `7ff1b6d3222e752c76d0e9aa786b399f620320af`; SHA-256 do `.crate`: `16f5094c54661b38d03bd7e50df373292118db60b585c08a411c6d840017fe7d` | GitHub Commit Search: zero resultados. REST de commit e fetch direto no repositório atual `dirs-dev/directories-rs`, para o qual o URL antigo redireciona: não localizaram o objeto. | Pin permanece sem recuperação. A página do release 6.0.0 reconhece o projeto/repositório atual, mas não recupera o commit ausente. [Release 6.0.0 no docs.rs](https://docs.rs/crate/directories/6.0.0). |

O resultado inicial P232 descreve fielmente o conjunto de remotes consultado naquela rodada. P246 acrescenta um remote que não havia sido consultado: o spin migrou do GitHub para Codeberg, onde o objeto exato continua alcançável. Isso corrige a disponibilidade atual do pin sem invalidar os dados ou hashes P232/P231.

## Conclusão e continuidade

Dos três pins, P246 recuperou `spin` em um remote alternativo; P247 comparou seus membros source e encontrou caminhos e conteúdos coincidentes. Depois, P248 recuperou `rand_core` no repositório próprio do projeto e comparou seus membros source com resultado coincidente. `directories` permanece sem recuperação após consultar Codeberg e as forks públicas disponíveis. As comparações estáticas não alteram o resultado do comando de empacotamento P233 nem cobrem os artifacts gerados. [P247](A00-P247-SPIN-0.9.9-ARCHIVE-SOURCE-CONTENT-COMPARISON-2026-12-13.md) · [P248](A00-P248-RAND-CORE-0.9.5-ARCHIVE-SOURCE-CONTENT-COMPARISON-2026-12-13.md).

P231/P232/P233 e seus CSVs/hashes permanecem preservados; nenhum status foi reescrito. Sem mudança de dependência, seleção, snapshot ou arquitetura. Notas N/D e Gate A00 PENDENTE.
