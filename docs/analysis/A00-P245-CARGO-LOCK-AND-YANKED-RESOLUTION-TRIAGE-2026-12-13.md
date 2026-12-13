# A00 P245 — locks alterados e dependências yanked no P233

Data: 13/12/2026. Estado: os cinco erros restantes de processo P233 são explicados por lockfiles desatualizados no source ou pelo estado atual do índice Cargo para versões yanked. Nenhum empacotamento foi repetido; os status P233 permanecem sem comparação completa. Gate A00 permanece PENDENTE.

## Objetivo, escopo e aceite

Reexaminar `base256emoji@1.0.2` e `base45@3.2.0`, cujos comandos P233 pararam ao detectar `Cargo.lock` modificado, e `hex-conservative@0.2.2`, `serde@1.0.229` e `serde_core@1.0.229`, cujos comandos falharam na resolução de versões yanked. O escopo compara os manifests/locks dos commits fixados com os manifests/locks originais dos `.crate` e o status atual das versões no crates.io.

Riscos: interpretar uma resolução atual como prova de que o `.crate` publicado não pôde ser criado no passado; confundir lock atualizado pelo Cargo com divergência de código; ou ler `archive_vcs_dirty=absent` no CSV como ausência de metadata. O aceite é registrar o que a evidência atual sustenta, preservar os dados P219/P231/P233 e não declarar equivalência sem comparação reproduzida.

## Método e limite

Foram lidos os manifests e locks fixados em upstream quando disponíveis, os manifests/locks dos archives locais já verificados por P219/P231 e os erros P233. O estado `yanked` foi consultado na API de crates.io em 13/12/2026. A [regra do Cargo resolver](https://doc.rust-lang.org/cargo/reference/resolver.html#yanked-versions) é ignorar releases yanked, exceto quando a versão já aparece no `Cargo.lock` ou há seleção explícita com `--precise`.

Nenhum Cargo, build, teste, script ou código de candidato foi executado nesta triagem. P245 é documental e mantém os status, CSVs e hashes existentes.

## Evidências

### Locks que o Cargo atualizou

| Crate | Source fixado | `.crate` oficial | Interpretação |
| --- | --- | --- | --- |
| `base256emoji@1.0.2` | O manifest no commit `f7cf4ae2c15123376d6634ca7aed005034b396ec` declara `1.0.2`, enquanto o `Cargo.lock` fixado registra o pacote raiz como `1.0.0`. | SHA-256 `b5e9430d9a245a77c92176e649af6e275f20839a48389859d1661e9a128d077c`; `Cargo.toml.orig` declara `1.0.2`; o archive não contém `Cargo.lock`. | O erro P233 de lock modificado é compatível com Cargo atualizando a entrada raiz obsoleta antes de empacotar. O archive sem lock não permite confirmar como o publicador preparou a árvore ou qual versão de Cargo usou. |
| `base45@3.2.0` | O manifest no commit `b9959a71143e0bd7b5f6ce547fe3c65f2031ad97` declara `3.2.0`, enquanto o `Cargo.lock` fixado ainda registra `base45@3.1.0`. | SHA-256 `240e56f4d3c453c36faacb695c535a4d5f8c7d23dac175014f32eb0a71012a03`; o `Cargo.lock` do archive registra `base45@3.2.0`; `.cargo_vcs_info.json` registra o mesmo commit com `dirty=true`. | A mudança de lock detectada por P233 corresponde ao ajuste necessário para refletir a versão do manifest. O lock publicado e `dirty=true` são compatíveis com uma árvore de publicação modificada, mas não provam que esse foi o comando ou a sequência do publicador. |

Fontes: [manifest e lock de base256emoji no commit](https://github.com/Jorropo/base256emoji/tree/f7cf4ae2c15123376d6634ca7aed005034b396ec), [manifest e lock de base45 no commit](https://github.com/opendevtools/base45/tree/b9959a71143e0bd7b5f6ce547fe3c65f2031ad97).

### Resolução de versões yanked

| Crate alvo | Dependência que bloqueou P233 | Lock no archive P219 | Estado consultado em 13/12/2026 |
| --- | --- | --- | --- |
| `hex-conservative@0.2.2` | `Cargo.toml.orig` declara `core2 ^0.3.2`; o erro P233 informa que `core2@0.3.2` e `0.3.3` estão yanked. | SHA-256 `fda06d18ac606267c40c04e41b9947729bf8b9efe74bd4e82b61a5f26a510b9f`; `Cargo.lock` dentro do archive seleciona `core2@0.3.3`. | API marca [`core2@0.3.2`](https://crates.io/api/v1/crates/core2/0.3.2) e [`core2@0.3.3`](https://crates.io/api/v1/crates/core2/0.3.3) como `yanked=true`. |
| `serde@1.0.229` | O manifest fixado declara `serde_core = "=1.0.229"`; o erro P233 informa que essa versão está yanked. | SHA-256 `4148590afebada386688f18773da617792bf2ef03ffc1e4cbd2b1d45b023e0ba`; `Cargo.lock` do archive fixa `serde_core@1.0.229` e `serde_derive@1.0.229`. | API marca [`serde_core@1.0.229`](https://crates.io/api/v1/crates/serde_core/1.0.229) como `yanked=true`. |
| `serde_core@1.0.229` | O manifest fixado contém uma dependência exata condicional `serde_derive = "=1.0.229"`; o erro P233 informa que essa versão está yanked. | SHA-256 `67dca2c9c51e58a4791a4b1ed58308b39c64224d349a935ab5039aa360942a48`; `Cargo.lock` do archive fixa `serde_derive@1.0.229`. | API marca [`serde_derive@1.0.229`](https://crates.io/api/v1/crates/serde_derive/1.0.229) como `yanked=true`. |

Fontes de manifests: [hex-conservative](https://github.com/rust-bitcoin/hex-conservative/blob/aa446481ebc35979008e20f929bbb1fd2dfec87c/Cargo.toml), [serde](https://github.com/serde-rs/serde/blob/7fc3b4c30c94f73a96ebd1553f2b090d928fc3a8/serde/Cargo.toml) e [serde_core](https://github.com/serde-rs/serde/blob/7fc3b4c30c94f73a96ebd1553f2b090d928fc3a8/serde_core/Cargo.toml).

Os archives armazenam locks que incluem as versões usadas na publicação. A tentativa P233 resolveu contra o índice atual e falhou nos casos yanked; isso é coerente com a regra do Cargo se o lock ativo do checkout não continha as mesmas seleções. O conteúdo dos locks no `.crate` não demonstra, por si, qual lock estava no checkout do publicador.

## Limitação adicional no CSV P233

Nos registros em que `cargo package` falha, `process_candidate` retorna antes de abrir o archive de entrada e preenche `archive_vcs_dirty` com `absent`. O campo não descreve o metadata real nesses casos. Exemplo: a linha P233 de `base45@3.2.0` mostra `archive_vcs_metadata=present` e `archive_vcs_dirty=absent`, enquanto a leitura direta de `base45-3.2.0.crate/.cargo_vcs_info.json` mostra `git.dirty=true`. A saída P233 preserva status e hashes, mas não deve ser usada para concluir o dirty flag dos archives que não chegaram à etapa de comparação.

## Conclusão e continuidade

Os dois erros de lock são compatíveis com locks source anteriores às versões atuais dos manifests; um archive oficial exclui o lock e o outro o contém atualizado junto com `dirty=true`. Os três erros de resolução são explicados pela política atual de yanked e por locks incluídos nos archives que registram as versões exatas necessárias. Isso contextualiza os cinco erros, mas não reproduz os archives a partir dos pins nem prova o procedimento do publicador.

P245 não altera os status/CSVs P233 nem promove qualquer crate a equivalente. P233 deve ser lido com a limitação de `archive_vcs_dirty` acima. Para fechar a comparação, uma etapa futura precisa preservar o lock do archive como insumo de resolução quando disponível, distinguir lock gerado de conteúdo fonte e capturar metadata do archive antes de tentar empacotar.

Após P243–P245, os 13 registros P233 foram contextualizados: cinco esperavam um nome de artifact incorreto ou não apontaram ao membro certo; três tentaram empacotar membros default auxiliares; dois atualizaram `Cargo.lock` e foram recusados; três não resolveram dependências atualmente yanked. Nenhum dos 13 foi promovido a comparação equivalente. Gate A00 permanece PENDENTE.

Sem mudança de dependência, seleção, snapshot ou arquitetura. Nenhum teste, build, script ou código de candidato foi executado.
