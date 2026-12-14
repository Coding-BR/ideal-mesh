# Registro de mudança — filtros Nextest e escopo do unit graph (P339)

- **Data:** 14/12/2026.
- **Objetivo:** verificar se os filtros P292 mudam as unidades Cargo e se Nextest pode emitir o unit graph no mesmo fluxo.
- **Escopo:** revisão estática da tag Nextest 0.9.152, documentação de filtros/listagem e contrato do Cargo; atualização documental P337/P325.
- **Resultado:** filtros selecionam listagem/execução de testes depois da preparação de binários e não mudam packages/alvos/features Cargo. O Nextest repassa `--unit-graph`, mas sua etapa de build consome stdout como mensagens Cargo para montar `BinaryList`; a compatibilidade com JSON do unit graph não foi demonstrada.
- **Decisão documental:** P337 continua sendo o plano Cargo dos argumentos registrados, sem representar lista filtrada, execução Nextest ou etapa serial. Não coletar por `cargo nextest run --unit-graph` sem interface compatível comprovada.
- **Evidência:** [fonte Nextest 0.9.152 — build e parser de mensagens](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.152/cargo-nextest/src/dispatch/core/base.rs), [opção encaminhada ao Cargo](https://github.com/nextest-rs/nextest/blob/cargo-nextest-0.9.152/cargo-nextest/src/cargo_cli.rs), [modelo do Nextest](https://nexte.st/docs/design/how-it-works/), [filtros](https://www.nexte.st/docs/filtersets/reference/) e [unit graph do Cargo](https://doc.rust-lang.org/cargo/reference/unstable.html#unit-graph).
- **Verificações:** leitura da fonte exata e documentação oficial; `git diff --check` após edição. Sem build, teste ou execução Nextest.
- **Arquitetura:** sem mudança; sem código, dependências, workflow, snapshot ou ADR. P35 e Gate A00 continuam pendentes.

[Relatório P339](../analysis/A00-P339-NEXTEST-FILTER-UNIT-GRAPH-SCOPE-2026-12-14.md).
