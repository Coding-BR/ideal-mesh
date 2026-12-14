# A00 P255 — comparação de crates em subdiretórios de workspaces

Data: 13/12/2026. Gate A00 permanece PENDENTE.

## Objetivo, escopo e critérios

Fechar duas das cinco linhas P243 em que o P233 não localizou o artifact esperado: `rand_chacha@0.3.1` e `dirs-sys-next@0.1.2`. P243 identificou que os manifests corretos ficam em subdiretórios de workspaces, enquanto o P233 dirigiu Cargo ao manifest raiz. O objetivo aqui é comparar os arquivos publicados aos blobs dos commits nos subdiretórios corretos, sem reconstruir ou executar código.

Escopo: conferir hashes P219/P231, buscar os commits pinados, apontar `cargo package --list` aos manifests dos membros e comparar os membros não gerados por Cargo com blobs Git por OID. Risco principal: confundir a lista da workspace com o conteúdo do pacote-alvo. Critério de aceite: pin, membro, paths, contagens e hashes ficam registrados; as duas conclusões não alteram CSVs históricos P233 e não são ampliadas para build/runtime.

## Método

Os archives locais foram verificados contra os checksums fixados em P219/P231. Cada tar lista somente arquivos regulares sob o prefixo do pacote, sem caminho fora do prefixo. Os commits foram obtidos por fetch raso e conferidos por SHA. `cargo package --list --no-verify --offline --manifest-path <manifest-do-membro>` foi usado apenas para listar os arquivos que Cargo seleciona no membro correto; `--list` não cria archive e `--no-verify` não compila o pacote.

Para o confronto de conteúdo, comparei o OID Git de cada membro extraído ao blob no commit e caminho do subcrate. `Cargo.toml.orig` foi comparado ao `Cargo.toml`-fonte do membro; `.cargo_vcs_info.json`, `Cargo.toml` normalizado e `Cargo.lock` foram excluídos do conjunto de source conforme a classificação P233. A coluna por arquivo registra os OIDs: [CSV P255](sbom/A00-P255-UPSTREAM-WORKSPACE-PACKAGE-SOURCE-COMPARISON-2026-12-13.csv).

## Resultados

| Crate | Commit e subdiretório | SHA-256 do `.crate` | Lista Cargo / membros archive | Source comparado | Resultado |
|---|---|---|---:|---:|---|
| `rand_chacha@0.3.1` | [`98a0339f99ecfe0467b2829c329bd8b7525a1c21`](https://github.com/rust-random/rand/tree/98a0339f99ecfe0467b2829c329bd8b7525a1c21/rand_chacha), `rand_chacha/` | `e6c10a63a0fa32252be49d21e7709d4d4baf8d231c2dbce1eaa8141b9b127d88` | 12 / 11 | 9/9 OIDs iguais | Match de source e membership no membro correto |
| `dirs-sys-next@0.1.2` | [`a3b404648ab17c66dfe8321174c0d010d214f4fe`](https://github.com/xdg-rs/dirs/tree/a3b404648ab17c66dfe8321174c0d010d214f4fe/dirs-sys), `dirs-sys/` | `4ebda144c4fe02d1f7ea1a7d9641b6fc6b580adcfa024ae48797ecdeb6825b4d` | 10 / 9 | 7/7 OIDs iguais | Match de source e membership no membro correto |

Em ambos, o único item que `cargo package --list` listou além dos membros do `.crate` foi `Cargo.lock` da workspace. Nenhum arquivo do pacote publicado estava ausente da lista Cargo, e nenhum membro adicional do archive foi observado. Os manifests dos membros declaram exatamente nome e versão dos archives: `rand_chacha@0.3.1` e `dirs-sys-next@0.1.2`.

## Resultado para P243/P233

As mensagens P233 `cargo package não gerou rand_chacha-0.3.1.crate` e `cargo package não gerou dirs-sys-next-0.1.2.crate` ocorreram porque aquela execução usou os manifests raiz `rand` e `dirs-next`, não porque o source dos membros divergiu do conteúdo publicado. P255 fecha a comparação de source dos dois casos por path correto: os nove e sete membros comparados coincidem byte a byte, respectivamente, e seus conjuntos de membros do pacote coincidem depois de separar `Cargo.lock` e artifacts Cargo.

P233, P243 e os respectivos CSVs/hashes ficam preservados como registros da execução e diagnóstico originais. As outras três linhas P243 (`http`, `reqwest`, `directories-next`) continuam sem comparação corrigida. Os três erros de seleção default de workspace em P244 (`redb`, `gimli`, `object`) também continuam sem comparação corrigida.

## Limites

Esta análise compara o archive do registry a blobs no source fixado e confirma a lista de files do membro com Cargo 1.100.1. Não recriou os `.crate` em outro processo de publicação, não autentica publicador, não valida obrigações legais e não executa scripts, build, testes, fuzzing, runtime ou interoperabilidade. Nenhuma dependência, nota, seleção, ADR, requisito, arquitetura ou snapshot mudou.
