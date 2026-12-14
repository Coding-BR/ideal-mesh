# A00 P339 — filtros Nextest e escopo do unit graph

Data: 14/12/2026. **Revisão estática da versão Nextest 0.9.152; nenhum comando Nextest, build, teste ou runtime foi executado.**

## Objetivo e critério

Determinar se os filtros do workflow P292 reduzem o grafo de unidades do Cargo e se `cargo nextest run --unit-graph` fornece uma coleta exata desse grafo. Aceite: conferir o código da tag Nextest 0.9.152, a documentação dos filtros/listagem e o contrato do unit graph Cargo, sem executar o candidato.

## Escopo e fontes

- Repositório Freenet `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`, comando e filtros registrados em P292.
- Fonte da tag [`cargo-nextest-0.9.152`](https://github.com/nextest-rs/nextest/tree/cargo-nextest-0.9.152), sobretudo [`dispatch/core/base.rs`](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.152/cargo-nextest/src/dispatch/core/base.rs) e [`cargo_cli.rs`](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.152/cargo-nextest/src/cargo_cli.rs).
- [Modelo de build/listagem/execução do Nextest](https://nexte.st/docs/design/how-it-works/), [referência de filtros](https://www.nexte.st/docs/filtersets/reference/) e [unit graph do Cargo](https://doc.rust-lang.org/cargo/reference/unstable.html#unit-graph).

## Resultado

Na tag 0.9.152, o Nextest prepara a invocação de build com `cargo test --no-run --message-format=json` e aplica as opções Cargo de pacote, alvo e features. Depois, captura as linhas do stdout e as passa para `BinaryListBuilder::process_message_line` para montar a lista de binários. A documentação da API descreve esse builder como consumidor de mensagens Cargo.

`--unit-graph` é aceito como opção e encaminhado ao Cargo, mas o código não contém um caminho que leia ou devolva o schema do grafo. O Cargo documenta essa opção como saída JSON do grafo e retorno sem compilar. Esse formato não é o fluxo de mensagens JSON de build que o Nextest entrega ao `BinaryListBuilder`. Assim, a compatibilidade de `cargo nextest run --unit-graph` não pode ser afirmada; pela análise estática, a opção conflita com a etapa que espera mensagens de build. O comando não foi tentado.

Os filtros Nextest não são argumentos de seleção Cargo. Depois que Cargo prepara os binários segundo packages, alvos e features, os filtros determinam quais binários são consultados para enumerar testes e quais casos são selecionados; um filtro que sempre exclui um binário pode evitar até a consulta do harness desse binário. Isso pode reduzir consulta/execução de testes, mas não reduz as unidades da invocação de build Cargo. Uma coleta Cargo com a seleção de packages/alvos/features correspondente continua útil como plano de build, mas não descreve a lista de testes filtrada nem as execuções seriais subsequentes.

## Consequência para P337/P325

1. A ressalva P337 fica delimitada: os filtros e a etapa serial do Nextest não são reproduzidos pelo unit graph, mas os filtros não modificam a seleção Cargo nem exigem reduzir o grafo.
2. A invocação P337 com `cargo test --unit-graph` representa uma observação do plano de unidades Cargo para os argumentos registrados. Não declarar que seja a execução do Nextest nem que prove unidades compiladas ou testes executados.
3. Não usar `cargo nextest run --unit-graph` como coletor até existir uma interface que capture o JSON do Cargo antes do parser de mensagens do Nextest e tenha evidência de compatibilidade.
4. O workflow ainda executa cenários test-network numa etapa serial separada; os filtros da suite principal não substituem essa seleção.

## Escopo, risco e aceite

- **Interfaces afetadas:** apenas a interpretação documental de `cargo_unit_graph` e `nextest_filters` em P325; sem mudança no schema, ferramenta, workflow ou arquitetura.
- **Risco residual:** conclusão inferida da fonte e documentação da tag; não foi comprovada por invocação, e o unit graph é uma interface Cargo instável/nightly.
- **Aceite:** fonte da versão observada revisada, ordem build/list/filtro delimitada e caminho de captura direta pelo Nextest rejeitado como não demonstrado. P35 e Gate A00 continuam pendentes.

## Estado

Somente leitura do código upstream versionado, documentação oficial e artefatos documentais P292/P337/P325. Sem build, teste, execução Nextest, dependência, código, snapshot ou ADR. `cargo nextest run --unit-graph` não foi executado.
