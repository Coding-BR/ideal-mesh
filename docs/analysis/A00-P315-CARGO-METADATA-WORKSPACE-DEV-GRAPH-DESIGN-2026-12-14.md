# A00 P315 — desenho de coleta dos grafos dev/workspace para P35

Data: 14/12/2026. **Análise de documentação oficial do Cargo e da ferramenta local; nenhum comando Cargo foi executado contra os pins candidatos.**

## Objetivo, escopo, riscos e aceite

- **Objetivo:** converter a limitação P314 em um método de coleta que preserve edge kinds, Package IDs, seleção de workspace, features e exclusões dos comandos P292.
- **Escopo:** documentação oficial atual do Cargo Book, código `tools/mesh-architecture/src/sbom.rs` e perfis P292/P314.
- **Risco:** um grafo abrangente demais pode parecer fiel e ainda representar features ou membros diferentes do comando de teste real.
- **Aceite:** escolher as fontes de dados para identidade, edges e seleção sem afirmar que qualquer catálogo foi gerado.

## O que cada interface Cargo expõe

`cargo metadata --format-version 1` oferece uma representação estruturada: `workspace_members`; nós em `resolve.nodes` identificados por Package ID; dependências `deps` com `pkg` e `dep_kinds` (`kind` normal/build/dev e `target`); e features ativas por nó. A documentação diz que o `resolve` cobre o workspace e que features dependem do pacote corrente/selecionado. `--filter-platform` restringe esse resolve ao alvo. Um workspace virtual declara `resolve.root` como `null`. A interface de metadata documentada não expõe a exclusão de membros que o job P292 usa. [Cargo metadata — formato e opções](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html).

`cargo tree` oferece o controle da seleção de pacotes: `--workspace`, `--exclude`, `--package`, `--target`, `--features`, `--no-default-features` e `--edges` por kind. Também permite saída por profundidade e apresentação customizada. Isso é relevante para reproduzir a exclusão do `freenet-ping-types` na suite P292. A documentação atual lista `normal`, `build` e `dev` como edge kinds selecionáveis. [Cargo tree — edges, seleção e features](https://doc.rust-lang.org/cargo/commands/cargo-tree.html).

CycloneDX 1.6 serializa relações como `dependsOn`/`provides`; a relação `dependsOn` não carrega um `kind` Cargo por aresta. Portanto, os edge kinds precisam permanecer num sidecar de proveniência se a análise precisar distinguir cada aresta. O SBOM padrão deve declarar no componente-raiz quais kinds foram incluídos e conter a união `dependsOn`, sem inventar campos fora do schema. [CycloneDX 1.6 — modelo de dependências](https://www.cyclonedx.org/guides/sbom/external-references#page=48) · [JSON Schema oficial](https://github.com/CycloneDX/specification/blob/master/schema/bom-1.6.schema.json).

O `cargo metadata` usado hoje pelo gerador não recebe os flags de feature/target; depois ele invoca `cargo tree` apenas com `--edges normal,build --package`. Assim, seu JSON de metadata não pode ser tratado como registro da mesma seleção da suite; e o tree não fornece hoje ao `Graph` a classe de cada aresta nem aceita uma floresta workspace no parser.

## Método recomendado para a extensão

1. **Manter o caminho P217/P218 inalterado:** o modo legado continua package-scoped, normal/build e uma raiz; nenhuma saída histórica deve mudar.
2. **Usar Package IDs como identidade interna:** metadata fornece IDs para distinguir fontes e versões. Ao mapear os nós do tree, se nome/versão corresponder a mais de um ID no catálogo, abortar em vez de escolher uma origem.
3. **Preservar a seleção de Cargo tree:** aceitar workspace, exclusions, target e flags de features. Para o perfil Freenet, copiar exatamente `--workspace`, `--exclude freenet-ping-types`, `--no-default-features` e a lista de features P292, além do alvo escolhido para P35. Metadata sozinho não substitui essa seleção.
4. **Manter a closure e os tipos de aresta:** P319 confirmou em FIPS v0.5.3 e Freenet v0.2.177 que somar árvores filtradas por kind perde nós e features. Coletar uma árvore combinada para closure/features da seleção do teste. Cruzar seus pares observados com Package IDs/`dep_kinds` do metadata para tipar arestas; resolver target/cfg e packages ambíguos antes de emitir o sidecar. Uma árvore `--edges dev` isolada não mostra toda dependência normal/build dos crates dev alcançados.
5. **Representar múltiplos roots sem aresta inventada:** para workspace, emitir um CycloneDX por pacote raiz selecionado, cada um com sua closure e a seleção comum do workspace no `audit:dependency-profile`; compartilhar lock/hash, host/alvo e commit. O conjunto de BOMs demonstra a união das closures sem criar uma dependência artificial entre membros.
6. **Manter atlas legado compatível:** `atlas cargo`, `cargo-svg` e `cargo-evidence` hoje exigem exatamente três SBOMs, um por perfil candidato. Um conjunto com N roots Freenet não cabe nesses comandos. Antes de ingerir o novo corpus, adicionar uma entrada/fluxo próprio com quantidade variável e manter os três comandos P217/P218 sem alteração; não fazer o atlas de produção absorver raízes de teste como se fossem candidatos adicionais.
7. **Validar cobertura por conjuntos:** antes de congelar o cache, comparar a união dos purls/IDs alcançados pelos roots selecionados com a saída da floresta tree do mesmo perfil, conferir sidecar de edge kinds e features e registrar membros excluídos, filtros e hashes de cada arquivo. Não exigir igualdade cega com metadata quando ele inclui membros que o comando de teste exclui.

O sidecar recomendado é JSON determinístico, com versão de schema, commit upstream, hash de lock, perfil/alvo, hash do SBOM, features por Package ID e arestas `{from, to, kind, target}` referenciadas por BOM-ref. Ordenar raízes/arestas, registrar a soma SHA-256 do sidecar no recibo e fazer o fluxo de atlas conferir que `from`/`to` existem no BOM e que a união tipada coincide com o `dependsOn` CycloneDX. Como o PURL local atual é `name@version`, qualquer colisão de identidade deve falhar antes de produzir BOM/sidecar, não ser resolvida por ordem de leitura. P318 define o requisito de features; P319 documenta que closure/feature sets devem vir da árvore combinada.

## Rechecagem P320 do cruzamento Freenet

No pin Freenet P292 em host Windows→alvo Linux, P320 associou todas as 1.690 arestas par+kind da árvore combinada à união de metadata filtrado para `host-tuple` e Linux; zero ausentes, colisões ou pares sem correspondência. Foram 6 host-only, 70 Linux-only e 1.614 comuns. Isso valida o cruzamento por kind para a seleção observada, não a aplicação de todo `dep_kinds[].target`: 31 pares selecionados têm declarações múltiplas; 16 grupos par+kind da árvore preservam múltiplas condições (23 no metadata host+Linux inteiro). Resolver cfg e repetir host=alvo Linux seguem critérios para o sidecar/P35. [P320](A00-P320-CARGO-TREE-METADATA-EDGE-KIND-RECONCILIATION-2026-12-14.md).

## Rechecagem P321 em container Linux

P321 mostra que a mesma seleção P292 sob host Cargo Linux/target Linux retorna metadata idêntico para `host-tuple` e alvo explícito, e concilia 1.686 arestas tipadas sem nó/aresta ausente. A árvore remove seis arestas e três nós exclusivos do host Windows e acrescenta duas arestas de build Linux; features permanecem iguais nos 534 nós comuns. A comparação é útil para cobertura e host=alvo, mas Docker Desktop/WSL2 não foi aceito como laboratório P35, e predicates `target` múltiplos ainda precisam de resolução. [P321](A00-P321-CARGO-LINUX-CONTAINER-HOST-TARGET-RECONCILIATION-2026-12-14.md).

## Rechecagem P322 dos predicates Linux

Para o alvo Linux GNU, P322 encontrou predicate ativo para todos os 1.686 pairs+kind; 14 dos 16 grupos múltiplos ficaram com uma única declaração ativa. Dois pares `freenet-stdlib → serde_with` conservam `*` e `cfg(any(unix, windows))` ativos e exigem política explícita de proveniência. A resolução vale só para esse triple sem cfg/rustflags adicionais; o coletor deve repetir a avaliação e validar o crosswalk antes de emitir sidecar. [P322](A00-P322-CARGO-TARGET-CFG-PREDICATE-RESOLUTION-2026-12-14.md).

### Perfil Freenet usado como referência

O comando CI P292 executa Nextest no workspace, exclui `freenet-ping-types`, desativa defaults e seleciona `trace,websocket,redb,wasmtime-backend,testing,freenet/quic-panic-injection,freenet/test-network`, com filtros de testes/binários. Depois executa parte da suite test-network em série com a mesma seleção de workspace/features. Portanto, o primeiro catálogo deve ter uma identidade explícita para essa seleção; o build default anterior é outro perfil. [P292 e CI pinada](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md) · [P314 — cobertura atual](A00-P314-P35-DEV-SBOM-GENERATOR-COVERAGE-2026-12-14.md).

Os filtros Nextest determinam quais testes rodam; não são por si só um filtro de dependências Cargo. O relatório deve registrar os filtros mesmo quando duas execuções compartilham o mesmo grafo Cargo. A resolução da versão/toolchain Cargo também precisa acompanhar os pins em cada coleta, pois a documentação consultada reflete o Cargo atual e os candidatos fixam toolchains diferentes.

## Limites e próximo passo

Esta análise não prova que cada saída CycloneDX proposta valida na versão de schema usada, não modifica o gerador e não produz grafo de candidato. P318 encontra a lacuna das features resolvidas; [P319](A00-P319-CARGO-TREE-EDGE-KIND-UNION-RECHECK-2026-12-14.md) demonstra em ambos os pins que a união de closures por kind perde nós e features, então o perfil deve partir da árvore combinada. Antes da implementação, definir CLI, identidade do componente raiz por arquivo, esquema/hash do sidecar de edges/features e entrada dedicada no atlas; resolver target/cfg no cruzamento metadata/tree; depois cobrir florestas, duplicidade de Package ID, edge kinds, feature/target, lock hash e compatibilidade dos comandos atuais. Nenhum teste, build, script, benchmark ou runtime foi executado nesta análise. Sem mudança de dependência, snapshot, ADR, seleção ou arquitetura; P35 e Gate A00 permanecem PENDENTES.

## Proveniência sobreposta — P323

P323 encontrou nos dois manifests `freenet-stdlib` declarações globais e Unix/Windows de `serde_with` com configurações de features diferentes. O sidecar deve preservar um registro por declaração, incluindo predicate e pedido de features; a presença da aresta par+kind é a projeção de pelo menos uma declaração ativa. O total de declarações ativas não deve ser confundido com o total de arestas. [P323](A00-P323-SERDE-WITH-OVERLAPPING-DECLARATION-PROVENANCE-2026-12-14.md).

## Crosswalk de declarações — P324

P324 mediu 1.856 linhas `dep_kinds` no `resolve` Linux; a chave por Package IDs + kind + target é única. Para ligar cada linha à declaração e preservar `req`/features, a chave de nome falha em dois aliases e pacote/source/kind/target ainda deixa 14 candidatos múltiplos. O crosswalk deve aplicar requisitos Cargo-compatible, exigir um único Package ID por declaração e falhar fechado se o destino for ausente/ambíguo; várias declarações do mesmo destino/kind/target ficam preservadas. [P324](A00-P324-CARGO-DECLARATION-TO-RESOLVED-EDGE-CROSSWALK-2026-12-14.md).


## Contrato proposto do sidecar — P325

P325 propõe schema v1 com seleção Cargo, hashes, roots/BOMs, Package IDs, features por pacote e edges agrupadas por destino/kind/target com declarações preservadas. O atlas validaria closures por root e a igualdade entre a projeção de edges e dependsOn. P315 não considera resolvida a origem exata de features workspace/exclusion/dev; semver, cfg, CLI multi-root e schema formal também permanecem pendentes. [P325](A00-P325-CARGO-SIDECAR-V1-CONTRACT-2026-12-14.md).

## Reconciliação de features — P326

P326 comparou a saída real `cargo tree -f "{p} {f}"` com o metadata no pin Freenet/Cargo 1.95.0. No alvo Linux, 25/534 chaves têm features adicionais no metadata; `--no-dedupe` e remover a exclusão mantêm as mesmas 25, e a visão `--target all` ainda deixa 10. A origem de `resolved_features` continua sem prova; as listas solicitadas na CLI, observadas no tree e registradas pelo metadata devem continuar separadas no contrato. [P326](A00-P326-CARGO-TREE-RESOLVED-FEATURE-RECONCILIATION-2026-12-14.md).

## Delta por dependência opcional — P327

P327 explica um dos deltas: `syn/fold` chega no metadata pelo ramo `bit-vec → borsh → borsh-derive`, embora `borsh` seja opcional, não esteja nas features resolvidas de `bit-vec` e não apareça na árvore P292. A evidência direta favorece a árvore selecionada para descrever features visíveis do perfil; o metadata permanece fonte de IDs e declarações somente após filtrar/conciliar arestas ativas. Os outros deltas e a relação com unidades Nextest continuam sem prova. [P327](A00-P327-CARGO-METADATA-OPTIONAL-EDGE-FEATURE-DELTA-2026-12-14.md).

## Outros ramos opcionais — P328

P328 ligou `ring/std` à dependência opcional `hickory-proto → ring` (sem a feature `dnssec-ring`) e `tinyvec/grab_spare_slice` à dependência opcional `bs58 → tinyvec`. Os manifests de `serde_with` contêm relações fracas que são candidatas para `serde_json/alloc` e `time/serde-well-known`, ainda sem atribuição confirmada. Assim, a reconciliação de features deve considerar status opcional/weak e alvo, e continuar separando metadata do tree selecionado. [P328](A00-P328-CARGO-OPTIONAL-FEATURE-DELTA-TRIAGE-2026-12-14.md).

## Deltas restantes no perfil amplo — P329

P329 encontrou declarações ligadas a `base64ct/alloc` em `phc` e `spki`, pedidos opcionais de `portable-atomic/require-cas` em `bytes`/`futures-core`, e a referência fraca `rustc-demangle?/std` sob `wasmtime-environ/std`. P331 cruzou as arestas: `phc` e `portable-atomic-util` são origens metadata demonstradas; `bytes`/`futures-core` não têm aresta correspondente ativa; a origem de `rustc-demangle/std` permanece candidata. Manter features do tree e do metadata em campos separados. [P329](A00-P329-CARGO-REMAINING-FEATURE-DELTA-TRIAGE-2026-12-14.md) · [P331](A00-P331-CARGO-METADATA-EDGE-FEATURE-CROSSWALK-2026-12-14.md).

## Cascata serde/time — P330

P330 fecha a relação downstream dos deltas: `time/serde-well-known` inclui `time/serde`, que pede `deranged/serde` e `time-macros?/serde`; o tree já inclui `time-macros` por `time/macros`. P331 encontra `schemars@0.9.0` e `@1.2.1` pedindo `serde_json/alloc` em ramos metadata-only; a árvore inversa não mostra `serde_with`, `tinystr` ou `schemars`. Para `time`, a árvore inversa tampouco mostra `serde_with`, e a origem de `serde-well-known` continua aberta. [P330](A00-P330-CARGO-SERDE-TIME-FEATURE-DELTA-CHAIN-2026-12-14.md) · [P331](A00-P331-CARGO-METADATA-EDGE-FEATURE-CROSSWALK-2026-12-14.md).

## Crosswalk por aresta — P331

P331 demonstra pedidos metadata de `base64ct/alloc` por `phc/alloc`, `portable-atomic/require-cas` por `portable-atomic-util`, e `serde_json/alloc` por duas versões de `schemars`; esses nós não fazem parte do tree amplo consultado. `bytes`/`futures-core` não têm arestas de entrada correspondentes e `tinystr` só declara `serde_json` como dev-dependency. `wasmtime-environ` continua candidato para `rustc-demangle/std`; a origem de `time/serde-well-known` não foi encontrada. O sidecar ainda não pode tratar as listas de features metadata como features exatas das unidades compiladas. [P331](A00-P331-CARGO-METADATA-EDGE-FEATURE-CROSSWALK-2026-12-14.md).

## Rechecagem da feature de time — P332

O nó metadata de `serde_with` tem `alloc,default,macros,std`, sem `time_0_3`; nenhum package pede `serde_with/time_0_3` e não há declaração direta para `time/serde-well-known`. A única referência de dependente é `time_0_3?/serde-well-known` em `serde_with/std`; segundo a semântica Cargo, `?/` só propaga a feature quando outra coisa já ativou a dependência opcional. Mesmo assim, metadata lista `time/serde-well-known`; a proveniência e o alcance exato da seleção metadata seguem pendentes. [P332](A00-P332-CARGO-TIME-WEAK-FEATURE-SOURCE-RECHECK-2026-12-14.md).

## Rechecagem da feature de rustc-demangle — P333

O nó metadata `wasmtime-environ` tem `std`, sem `demangle`; a feature `demangle` é que habilita a dependência opcional `rustc-demangle`. A árvore inversa mostra `rustc-demangle` somente via `backtrace` e sem features. Assim, a referência fraca `rustc-demangle?/std` não demonstra a origem do extra metadata. P332 e P333 deixam dois deltas sem proveniência, reforçando que a lista metadata não deve ser tratada como grafo de unidades compiladas sem reconciliar sua seleção. [P333](A00-P333-CARGO-RUSTC-DEMANGLE-WEAK-FEATURE-RECHECK-2026-12-14.md).

## Crosswalk do conjunto de nós — P334

P334 confirma 571 nós metadata contra 534 no tree Linux; 37 chaves aparecem apenas no metadata e têm entradas por arestas `normal`, sem explicação por `build`/`dev` ou por predicate de target inativo. O metadata lista 19 membros padrão, enquanto o tree P292 exclui um root; retirar a exclusão não muda as 534 chaves. A seleção de roots, portanto, não explica sozinha o delta. A causa dos nós e dos features correspondentes segue aberta; não classificar como bug do Cargo. [P334](A00-P334-CARGO-METADATA-TREE-WORKSPACE-NODE-CROSSWALK-2026-12-14.md).

## Arestas opcionais inativas — P335

P335 filtra o grafo metadata pelo estado das features e das declarações opcionais. A caminhada a partir dos 18 roots P292/Linux reproduz o conjunto do tree: 534 nós, sem extras ou ausências. Isso resolve a divergência de package set reportada em P326/P334. Os deltas de features agregadas em pacotes compartilhados, incluindo `time/serde-well-known` e `rustc-demangle/std`, continuam sem origem por aresta demonstrada; as features metadata não são tratadas como unidade de compilação. [P335](A00-P335-CARGO-METADATA-INACTIVE-OPTIONAL-EDGE-RECONCILIATION-2026-12-14.md).
