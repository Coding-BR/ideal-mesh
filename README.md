# Ideal Mesh

Projeto de protocolo interoperável em Rust. O repositório contém a especificação, ferramentas de governança e evidências de auditoria. O runtime de rede ainda não foi iniciado.

## Começar

- [Especificação v0.9](docs/SPEC-v0.9.md) e [decisão do processo de seleção](docs/adr/0005-audit-before-core.md).
- [Etapa 00](docs/audit/ETAPA-00.md), [candidatos](docs/audit/CANDIDATOS.md) e [matriz de avaliação](docs/audit/MATRIZ.md).
- [Plano de validação](docs/analysis/A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md) e [resumo dos bloqueios por papel](docs/analysis/A00-P409-PRIORITY-CANDIDATES-GATE-READINESS-REBASELINE-2026-12-15.md).
- [Mapa e snapshots](architecture/README.md) e [atlas documental](architecture/atlas.html).

## Estado atual

| Área | Situação |
|---|---|
| Governança | Ferramentas Rust para snapshots, atlas, recibos e evidências. |
| Bancada P35 | Aceite pendente. [Plano físico de referência](docs/analysis/A00-P478-DEDICATED-LAB-REFERENCE-BRAZIL-2026-12-15.md). |
| Escopo G1 | [D1–D8](docs/analysis/A00-P419-G1-D1-D8-OWNER-REVIEW-PACKET-2026-12-15.md) e [método de pontuação](docs/analysis/A00-P408-ROLE-ALIGNED-MATRIX-SCORING-DRAFT-2026-12-15.md) aguardam revisão do titular. |
| Fundação de rede | A00 pendente. Nenhum candidato selecionado ou integrado ao runtime. |

A [revisão P488](docs/analysis/A00-P488-FIPS-RX-WORKER-INTERLEAVING-2026-12-15.md) descreve um cenário sintético de intercalamento. A execução no candidato e a validação da bancada seguem pendentes.

O [plano P493](docs/analysis/A00-P493-PC-ANDROID-FIRST-TEST-2026-12-16.md) descreve o primeiro teste PC–Android proposto. A execução depende dos gates e da autorização de rede.

O titular escolheu priorizar PC–Android após A00 e o aceite P35. A [decisão P500](docs/changes/a00-p500-owner-pc-android-sequence-2026-12-16.md) registra a ordem e os limites. As [opções P497](docs/analysis/A00-P497-PC-ANDROID-FIRST-SCOPE-OPTIONS-2026-12-16.md) preservam as alternativas avaliadas.

O [guia P498](docs/analysis/A00-P498-OWNER-REVIEW-GUIDE-2026-12-16.md) resume as decisões para revisão do titular.

O [pacote P502](docs/analysis/A00-P502-G1-SCOPE-AND-SCORING-REVIEW-2026-12-16.md) reúne o escopo e a pontuação para revisão independente.

O [inventário Android](tools/mesh-platform-check/README.md) verifica pré-requisitos locais sem acessar aparelhos.

A [sonda Android](tools/mesh-android-probe/README.md) verifica a atividade Rust e o empacotamento em aparelho, sem rede.

## Ferramentas

Com Rust 1.100.1 e as dependências do workspace disponíveis, execute na raiz

~~~sh
cargo fmt --all -- --check
cargo test --locked --workspace
cargo run --locked -p mesh-architecture -- check
cargo run --locked -p mesh-architecture -- diff 0.8 0.9
~~~

- [Atlas e ferramenta de arquitetura](architecture/README.md) incluem o terminal e a interface desktop opcional.
- [Observador P35](tools/mesh-lab-observe/README.md) reúne verificações de evidência e bancada.
- [Histórico do índice anterior](docs/historico/README-ate-P488.md) preserva as referências acumuladas. Consulte também o [changelog](CHANGELOG.md).

## Segurança

Leia [SECURITY.md](SECURITY.md) e [AGENTS.md](AGENTS.md). A seleção de dependências de produção e a implementação do núcleo aguardam a decisão A00. O projeto público ainda não tem uma licença definida pelo titular.
