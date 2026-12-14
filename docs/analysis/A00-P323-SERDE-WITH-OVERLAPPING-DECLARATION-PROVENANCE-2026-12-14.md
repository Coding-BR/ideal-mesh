# A00 P323 — proveniência das declarações sobrepostas de `serde_with`

Data: 14/12/2026. **Inspeção estática da metadata P321/P292 e dos manifests de crates no cache Cargo local; sem alteração no código do projeto, build, teste ou runtime.**

## Objetivo e base

- **Objetivo:** identificar a origem e a semântica das duas declarações de `serde_with` que P322 encontrou ativas simultaneamente no alvo Linux.
- **Base:** Freenet `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`; metadata Linux P321 SHA-256 `F8E962C06644423327DB0019AB651DE78BF0C311B85C5187C10EF93D946706CD`.
- **Pacotes resolvidos:** `registry+https://github.com/rust-lang/crates.io-index#freenet-stdlib@0.1.40` e `...#freenet-stdlib@0.12.2`.
- **Fonte local examinada:** `Cargo.toml.orig` e `.cargo_vcs_info.json` dos dois pacotes extraídos em `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/`.

## Evidência

Nos dois manifests originais há uma declaração em `[dependencies]`:

`serde_with = { version = "3", default-features = false, features = ["macros", "alloc"] }`

E uma segunda declaração dentro de `[target.'cfg(any(unix, windows))'.dependencies]`:

`serde_with = { version = "3" }`

O `cargo metadata --filter-platform x86_64-unknown-linux-gnu` P321 representa isso para cada versão como dois registros `normal` não opcionais:

| Escopo | Target | Features pedidas | Features padrão |
|---|---|---|---|
| Declaração global | nenhum predicate (`*`) | `macros`, `alloc` | desativadas |
| Declaração condicionada | `cfg(any(unix, windows))` | nenhuma explicitamente | ativadas |

| Pacote | Commit em `.cargo_vcs_info.json` | SHA-256 de `Cargo.toml.orig` |
|---|---|---|
| `freenet-stdlib@0.1.40` | `bb8a36ebf78f6014ea6855901037b6f878a818ee` | `55a3427a90b88c8a12b80dfebf7016748bd3a20f32d7d66965fd11861723f1c3` |
| `freenet-stdlib@0.12.2` | `d0551de2e7942180fc5014bdecd08e10fa49887e` | `00c406fd2b43ef8d2f09e500678d5716876452455121250afb63aac96deff6d0` |

Assim, as duas linhas de cada pacote não são declarações equivalentes: diferem no target e no pedido de features padrão. As duas ficam ativas em Linux x86_64 GNU, como P322 avaliou. A metadata preserva ambas; a evidência local não incluiu o archive `.crate` nem seu checksum de registry.

## Recomendação para o sidecar

1. Conservar um registro por declaração de metadata, ligado ao par de Package IDs resolvidos e ao `kind`. Manter target original, versão requerida, `optional`, `uses_default_features` e features solicitadas.
2. Avaliar cada predicate contra o cfg do alvo e gravar o resultado por declaração. Para projetar apenas a existência da aresta par+kind, usar a regra “há ao menos uma declaração ativa”.
3. Não eliminar uma declaração ativa por deduplicação de par+kind. Uma projeção agregada pode ser derivada depois, mantendo os registros de origem disponíveis.
4. Preservar a distinção entre 1.686 arestas par+kind selecionadas e 1.688 declarações ativas somadas em P322. O segundo número conta proveniência, não novas arestas.

Esse resultado resolve os dois casos P322 para proveniência, mas não aprova uma implementação do sidecar, não cobre outros alvos e não encerra P35/Gate A00.

## Verificações e limites

Foram lidos os dois `Cargo.toml.orig`, os dois `.cargo_vcs_info.json` e os objetos `packages[].dependencies[]` correspondentes em `metadata-target.json` P321. Os hashes dos manifests foram calculados localmente. Nenhum build, teste, benchmark ou runtime foi executado; nenhuma dependência, seleção, arquitetura, ADR ou snapshot foi alterado.
