# A00 P320 — reconciliação de edge kinds entre Cargo tree e metadata

Data: 14/12/2026. **Resolução estática nos pins e toolchain declarados; nenhum build, script do candidato, teste ou runtime foi executado.**

## Objetivo, escopo, risco e aceite

- **Objetivo:** fechar a reconciliação por kind do perfil Freenet P292 que P319 deixou pendente.
- **Escopo:** Freenet `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`, clone temporário limpo; Cargo 1.95.0; host Windows x86_64 e alvo `x86_64-unknown-linux-gnu`; resolução offline/locked.
- **Risco:** metadata sem seleção de membro pode incluir o root excluído pelo comando da CI; a árvore em host Windows→Linux pode reunir arestas de build do host e do alvo solicitado. Vários `dep_kinds[].target` para o mesmo par também podem ser superdeclarados num sidecar.
- **Aceite:** tipar as arestas realmente impressas pela árvore combinada, comparar com metadata filtrado para host e alvo e contar os casos ainda ambíguos, sem dizer que o resultado representa unidades compiladas pelo Nextest.

## Seleção e método

A árvore reproduziu `--workspace --exclude freenet-ping-types --target x86_64-unknown-linux-gnu --no-default-features --features trace,websocket,redb,wasmtime-backend,testing,freenet/quic-panic-injection,freenet/test-network --edges normal,build,dev`. O Cargo tree em indentação padrão imprime `[build-dependencies]` e `[dev-dependencies]` sob cada pacote; arestas sem esses cabeçalhos são normais. Um parser de leitura única associou cada cabeçalho às arestas filhas na mesma coluna.

Comandos principais executados no clone Freenet, com os flags P292:

    rustup run 1.95.0 cargo tree --offline --locked --quiet --manifest-path Cargo.toml --workspace --exclude freenet-ping-types --target x86_64-unknown-linux-gnu --no-default-features --features "trace,websocket,redb,wasmtime-backend,testing,freenet/quic-panic-injection,freenet/test-network" --edges normal,build,dev --format "{p}|{f}" --color never
    rustup run 1.95.0 cargo metadata --offline --locked --quiet --manifest-path Cargo.toml --format-version 1 --filter-platform host-tuple --no-default-features --features "trace,websocket,redb,wasmtime-backend,testing,freenet/quic-panic-injection,freenet/test-network"
    rustup run 1.95.0 cargo metadata --offline --locked --quiet --manifest-path Cargo.toml --format-version 1 --filter-platform x86_64-unknown-linux-gnu --no-default-features --features "trace,websocket,redb,wasmtime-backend,testing,freenet/quic-panic-injection,freenet/test-network"

Metadata foi consultado separadamente com `--filter-platform host-tuple` e `--filter-platform x86_64-unknown-linux-gnu`, mantendo os mesmos flags de features. Os Package IDs de ambos os mapas foram associados por `name@version`; não houve colisão dessa chave. Metadata não aceita a exclusão usada pela árvore, então a comparação ficou restrita aos pares que a árvore selecionou. O código existente em `tools/mesh-architecture/src/sbom.rs` ainda invoca metadata sem esses flags e analisa `cargo tree --prefix depth --edges normal,build` para uma raiz; nenhum coletor P315 foi implementado.

## Resultado da reconciliação

| Medida | Resultado |
|---|---:|
| Linhas da árvore combinada | 1.785 |
| Cabeçalhos de kind (30 build, 7 dev) | 37 |
| Packages/nós do metadata host-tuple | 610 |
| Packages/nós do metadata Linux | 571 |
| Nós do tree sem match ou com chave `name@version` ambígua | 0 |
| Roots Freenet após `--exclude` | 18 |
| Nós distintos `name@version` na árvore | 537 |
| Pares distintos source→dependency | 1.675 |
| Pares distintos source→dependency→kind | 1.690 |
| Pares com mais de um kind na árvore | 14 |
| Arestas tipadas sem correspondência no metadata host+alvo | **0** |
| Pares de árvore sem correspondência no metadata host+alvo | **0** |

As 1.690 arestas tipadas se distribuem em **6 só no host Windows**, **70 só no alvo Linux** e **1.614 em ambos**. Nenhuma ficou sem correspondência nos dois mapas. Exemplos host-only: `freenet@0.2.177 → winres@0.1.12` (`build`), `chrono@0.4.45 → windows-link@0.2.1` (`normal`) e `winres → toml`. Exemplos Linux-only: `tokio → libc` e `mio → libc` (`normal`). Isso confirma que uma árvore com `--target` Linux, executada neste host Windows, ainda pode incluir dependências de build do host.

Para **31 pares source→dependency selecionados**, o metadata filtrado contém mais de uma declaração distinta em `dep_kinds` (kind e/ou target). Em **16 pares+kind da árvore combinada** (23 no metadata host+Linux inteiro), aparecem múltiplas expressões `target`. Em `tokio → libc`, por exemplo, constam `cfg(unix)`, `cfg(target_os = "wasi")` e uma condição `tokio_unstable`; algumas são mutuamente exclusivas para os alvos desta análise. Portanto, a união host+alvo demonstra que o kind observado existe, mas não autoriza copiar todas as expressões como se fossem aplicáveis ao perfil.

## Decisão e próximo passo

Para este pin, cruzar os pares selecionados pela árvore combinada com metadata dos dois contextos resolveu a identidade e o kind de todas as arestas observadas, sem colisões `name@version` nem par sem correspondência. P315 pode usar esse cruzamento como validação de cobertura. O sidecar ainda precisa tratar `target` por condição efetivamente ativa: conservar as declarações brutas sem avaliação pode incluir alvos fora do perfil; escolher uma por ordem de leitura também seria incorreto.

A próxima coleta P35 deve repetir a seleção num host Linux nativo com Cargo 1.95.0, registrar host=alvo e comparar separadamente cada mapa e a árvore. Antes do sidecar, definir a resolução de cfg/target e falhar de forma fechada quando ela não puder ser demonstrada. Cargo tree continua sendo uma aproximação do grafo de compilação e não identifica exatamente todas as unidades que o Nextest executa. P35 e Gate A00 seguem pendentes.

## Arquitetura e verificações

Sem mudança de arquitetura, dependência, seleção, ADR ou snapshot. `cargo tree` e `cargo metadata` foram executados offline/locked somente para leitura; não houve build, teste, benchmark, script do candidato ou execução upstream. A verificação documental desta mudança será `git diff --check`.

## Adendo P321 — container Linux host=alvo sob WSL2

P321 repetiu o tree P292 no host Cargo `x86_64-unknown-linux-gnu` dentro de Docker Desktop/WSL2, com rede desativada e checkout/cache read-only. A árvore caiu de 537 para 534 nós e de 1.690 para 1.686 arestas tipadas: seis arestas/três nós só apareciam no tree Windows; duas arestas de build Linux só aparecem no tree Linux. Os 534 nós comuns mantiveram as features. Este container não satisfaz por si só o host P35; os 16 grupos par+kind com vários predicates `target` também permanecem. [P321](A00-P321-CARGO-LINUX-CONTAINER-HOST-TARGET-RECONCILIATION-2026-12-14.md).

## Adendo P322 — avaliação cfg do alvo Linux

P322 avaliou os predicates das arestas Linux em P321: os 1.686 pares+kind da árvore têm ao menos uma declaração ativa; 14/16 grupos múltiplos reduzem a um predicate ativo. Os dois restantes são as sobreposições `*` + `cfg(any(unix, windows))` de `freenet-stdlib → serde_with`; preservar ambas requer decisão de proveniência no sidecar. [P322](A00-P322-CARGO-TARGET-CFG-PREDICATE-RESOLUTION-2026-12-14.md).
