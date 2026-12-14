# A00 P322 — avaliação de predicates target no grafo Freenet Linux

Data: 14/12/2026. **Análise estática de metadata/tree P292 para `x86_64-unknown-linux-gnu`; nenhum código do projeto, build, teste ou runtime foi executado.**

## Objetivo e base

- **Objetivo:** resolver as múltiplas declarações `dep_kinds[].target` que P321 encontrou na seleção Linux host=alvo.
- **Base:** Freenet `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`; Cargo/rustc 1.95.0 na imagem P321; metadata alvo SHA-256 `F8E962C06644423327DB0019AB651DE78BF0C311B85C5187C10EF93D946706CD`; árvore combinada SHA-256 `99BE57AD5B1FFEFE0422209AA6BFC0D33F1490D34CEC4D897D3C2E6494513AED`.
- **Cfg do alvo:** saída de `rustc --print cfg --target x86_64-unknown-linux-gnu`: `target_arch=x86_64`, `target_os=linux`, `target_env=gnu`, `target_family=unix`, `unix`, little-endian e pointer width 64. Não havia `.cargo/config*`, `RUSTFLAGS` nem `CARGO_ENCODED_RUSTFLAGS` no container.

## Método

Foram avaliadas as expressões Cargo `*`, `all`, `any`, `not`, flags e pares chave/valor contra os cfgs publicados por rustc. Chaves que não aparecem nessa saída foram tratadas como falsas; isso inclui `tokio_unstable`, `miri`, `rustix_use_libc`, `rustix_use_experimental_asm` e `getrandom_backend` neste ambiente. Para cada aresta par+kind da árvore combinada, o resultado foi cruzado com todas as declarações target correspondentes em metadata filtrado para Linux. O avaliador foi uma análise descartável, não entrou no coletor nem no repositório.

## Resultado

| Medida | Resultado |
|---|---:|
| Arestas par+kind do tree verificadas | 1.686 |
| Arestas sem declaração metadata correspondente | 0 |
| Arestas sem predicate ativo para Linux | **0** |
| Grupos par+kind com vários predicates em metadata | 16 |
| Grupos com exatamente um predicate ativo | 14 |
| Grupos com múltiplos predicates ativos | 2 |
| Declarações distintas ativas somadas | 1.688 |

As duas exceções ativas são `freenet-stdlib@0.1.40 → serde_with@3.25.0` e `freenet-stdlib@0.12.2 → serde_with@3.25.0`, ambas kind `normal`. Nos dois pares, `*` e `cfg(any(unix, windows))` são verdadeiros para Linux. A aresta existe mesmo por causa de `*`, mas há duas declarações de origem ativas; o sidecar deve preservar ambas ou definir explicitamente como normaliza essa proveniência, sem apagar uma por ordem de leitura.

Nos outros 14 grupos, exatamente uma expressão de cada conjunto está ativa no alvo Linux. Exemplos: `cfg(unix)` é ativa e `cfg(target_os = "wasi")` não; `target_arch = "x86_64"` é ativa e `target_arch = "x86"` não; a condição `wasm32` de `zip` é falsa e `not(target_arch = "wasm32")` é verdadeira. Nenhum par+kind observado pelo tree ficou sem alguma declaração ativa.

## Decisão e limites

Para o perfil P292 em Linux x86_64 GNU, `target` deixa de ser ambíguo em 14 grupos; os dois pares `serde_with` mantêm duas declarações ativas com escopos sobrepostos. A futura implementação deve preservar predicates ativos com sua proveniência, documentar a política para sobreposição e falhar fechada se cfg personalizado ou ambiente divergente não puder ser resolvido.

O resultado é específico a esse triple, pin, conjunto de features e ausência de rustflags. Não valida outros alvos, não demonstra todas as unidades de compilação do Nextest e não aceita Docker Desktop/WSL2 como host do laboratório P35. Nenhum sidecar ou ferramenta de produção foi implementado.

## Verificações

Somente `cargo metadata`, `cargo tree` e `rustc --print cfg` no ambiente P321, todos offline e com o candidato read-only. Sem build, teste, benchmark ou runtime. Sem alteração de arquitetura, dependência, seleção, ADR ou snapshot.

## Proveniência das duas sobreposições — P323

P323 rastreou os dois casos `serde_with` aos manifests de `freenet-stdlib@0.1.40` e `@0.12.2`: cada um tem uma dependência global com `default-features = false` e features `macros, alloc`, além de outra sob `cfg(any(unix, windows))` com features padrão ativadas. São declarações ativas distintas, não duplicatas equivalentes. A recomendação do sidecar é preservar ambas por declaração e derivar a presença da aresta se qualquer uma estiver ativa. Assim, P322 tem 1.686 arestas par+kind e 1.688 declarações ativas somadas. [P323](A00-P323-SERDE-WITH-OVERLAPPING-DECLARATION-PROVENANCE-2026-12-14.md).
