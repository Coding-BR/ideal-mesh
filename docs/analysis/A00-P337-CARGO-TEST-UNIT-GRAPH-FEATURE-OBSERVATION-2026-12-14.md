# A00 P337 — observação de features pelo unit graph do Cargo

Data: 14/12/2026. **Consulta do plano de unidades; nenhum build, teste, Nextest ou runtime foi executado.**

## Objetivo e critério

Avaliar se o unit graph pode dar proveniência mais precisa às features de compilação do perfil P292/Freenet e definir o que ele permite afirmar no sidecar P325. O aceite exige identificar a versão/interface do Cargo, repetir a emissão, comparar o conjunto e as features agregadas com cargo tree e separar plano de compilação de execução real.

## Entrada, ferramenta e isolamento

- Freenet v0.2.177, commit 725d894a545d5c80abed12f53253413d800f336f, mesmo workspace e seleção P292/Linux.
- Unit graph: Cargo 1.102.0-nightly, commit 7eba9fe95aa9abbde5f1b15cdb27cc7e7e8d6e4e; rustc 1.102.0-nightly, commit a27f10be2667d9e20097e243fd5e9c25c6b5c7fe.
- Cargo foi instalado por rustup em imagem local derivada de rust:1.95.0-bookworm, base fixada em sha256:6258907abe69656e41cd992e0b705cdcfabcbbe3db374f92ed2d47121282d4a1. SHA-256 dos executáveis Cargo e rustc: bebf8bb6fd5ae7494d56658adbb729d3623806f08497c7f71cbe631dc5f095a3 e b704819da6744d6121fb9f19e71951b7e12926de0743d2b6b3ec1e73c33da9ab. A imagem local derivada tem ID sha256:a3a1d565e395034d2935b787b4c034e9a9a3fd019471bdf759aaae22ddabe29a. A instalação ocorreu antes da consulta isolada.
- Na consulta: rede Docker desativada, root filesystem somente leitura, checkout e Cargo registry somente leitura, saída em mount separado, /tmp e CARGO_HOME temporários, sem credenciais e sem capabilities Linux.
- O comando usa cargo test apenas para pedir o plano; o flag unit graph faz Cargo imprimir o grafo e retornar antes de compilar. A documentação do Cargo diz explicitamente que nada é compilado. A interface é instável/nightly e o schema serializado declara versão 1. [Documentação do unit graph](https://doc.rust-lang.org/cargo/reference/unstable.html#unit-graph).

Consulta executada, sem filtro Nextest:

    cargo +nightly-2026-12-14 test --unit-graph -Z unstable-options --offline --locked --workspace --exclude freenet-ping-types --target x86_64-unknown-linux-gnu --no-default-features --features "trace,websocket,redb,wasmtime-backend,testing,freenet/quic-panic-injection,freenet/test-network"

O cargo tree foi consultado com os mesmos packages, exclusão, alvo e features e com edges normal, build e dev. Seu arquivo contém 1.726 linhas e SHA-256 71cd514813bbcf3c67bbbf0b4347c02e66523e3734639fbf87c44ea810f39f67, exatamente igual ao arquivo P336 produzido por Cargo 1.95.0 estável. Isso confirma a igualdade dessa saída tree observada; não estabiliza nem valida a interface nightly do unit graph.

## Resultados

| Medida | Unit graph P337 |
|---|---:|
| Versão do schema unit graph | 1 |
| Unidades | 796 |
| Package IDs distintos | 534 |
| Referências de dependência entre unidades | 8.407 |
| Raízes no array do unit graph | 95 unidades-raiz |
| Modes | 630 build, 6 doctest, 72 run-custom-build, 88 test |
| Campo platform | 617 com x86_64-unknown-linux-gnu, 179 null |
| Packages com mais de um conjunto de features por unidade | 16 |

Os 534 Package IDs coincidem com os 534 packages do cargo tree P292; não há package extra ou ausente. Para cada package, a união das features de todas as unidades também coincide com a lista agregada do cargo tree: zero packages com delta e zero nomes de feature exclusivos em qualquer lado. Duas emissões idênticas do unit graph tiveram 1.370.800 bytes e o mesmo SHA-256: 0535702f882021ead1d5584fc02693c0ebc47bb6473c60551510b059e2448847.

A igualdade após agregação esconde variantes por unidade. Exemplos:

- memchr: uma unidade com features alloc,std e outra com alloc,default,std;
- libc: unidades com default,std e outras com default,extra_traits,std;
- pulley-interpreter: uma unidade sem features e outra com decode,disas,encode,interp,std.

Logo, cargo tree é suficiente para o vetor agregado por package observado neste perfil, mas não preserva todas as combinações de feature por unidade.

## Relação com o Nextest do pin

O workflow fixado executa cargo nextest run no workspace, exclui freenet-ping-types, pede as mesmas features e aplica filtros de teste e de quatro binários. Depois, executa alguns cenários test-network em etapa serial. P339 revisa a fonte da versão observada do Nextest: esses filtros afetam quais testes são listados/executados, mas não alteram a seleção de packages, alvos ou features passada ao Cargo. O unit graph P337 usa cargo test e não reproduz a listagem filtrada nem a etapa serial; registra também seis unidades doctest. Portanto, ele descreve o plano Cargo solicitado por este comando P337, não a execução/lista de testes do workflow. A opção --unit-graph do Nextest não foi usada: na versão observada, a saída de Cargo seria consumida como mensagens de build para montar a lista de binários, e a compatibilidade com o JSON do unit graph não está demonstrada. [P339](A00-P339-NEXTEST-FILTER-UNIT-GRAPH-SCOPE-2026-12-14.md).

A configuração [profile.ci] do Nextest define retries e timeouts dos testes; não é um profile de compilação Cargo. O workflow também informa linker clang e flag de link mold. O unit graph serializado não registra essas entradas nem prova que uma unidade foi compilada. A referência upstream fixada está em [ci.yml do commit P292](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/.github/workflows/ci.yml#L1275-L1290).

Durante a leitura do workspace, Cargo emitiu um aviso de dependência de workspace arrayvec não usada. Nenhum build script, candidato, teste ou binário foi iniciado.

## Decisão para P325

1. Manter cargo_metadata_features e cargo_tree_features como observações distintas.
2. Acrescentar cargo_unit_graph como terceira fonte opcional, sempre vinculada à versão/hash do Cargo, versão de rustc, argumentos completos, alvo, roots/exclusões, schema unit graph e hash do arquivo bruto.
3. Se usado, preservar cada unidade separadamente com Package ID opaco, alvo, kind, mode, profile, platform, features e dependências unitárias. Não reduzir variantes a uma única lista por package; 16 packages deste perfil têm mais de um vetor.
4. Definir o valor como plano de unidades que Cargo entregaria ao compilador para aquela invocação. Não declarar que foram compiladas ou executadas sem recibo do build/Nextest correspondente. O unit graph é instável, e o comando de teste não reproduz os filtros do Nextest do workflow.
5. Não escolher ainda um campo universal resolved_features. A origem individual de time/serde-well-known (P332) e rustc-demangle/std (P333) permanece sem prova.

P337 fecha a consulta exploratória do unit graph no perfil P292 e refina o contrato documental do sidecar. Não implementa parser, schema, CLI ou gerador, e não autoriza código antes do Gate A00.

## Estado

Somente Cargo unit graph e cargo tree offline/locked, comparação estática com P336 e leitura do workflow/Nextest. Sem build, teste, execução de Nextest, benchmark, código, dependência, snapshot ou ADR. O container desta coleta não substitui aceite do host P35; Gate A00 permanece PENDENTE.
