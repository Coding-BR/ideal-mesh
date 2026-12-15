# G0 P425 — rechecagem do GitHub Actions no commit P424

Data: 15/12/2026. **Consulta read-only do workflow disparado pelo push; nenhuma execução manual foi iniciada.**

## Objetivo, escopo e aceite

- **Objetivo:** confirmar que o commit P424 chegou ao GitHub sob a conta Coding-BR e verificar o resultado do workflow automatizado associado.
- **Escopo:** run e job públicos do Actions, SHA, ator, passos do job, workflow versionado e membros/testes do workspace local.
- **Risco:** interpretar a CI de governança como validação do runtime Ideal Mesh ou dos candidatos A00.
- **Aceite:** o run precisa apontar para o SHA P424 exato e concluir com sucesso; o escopo coberto deve ser descrito conforme o workflow e o workspace atuais.

## Resultado observado

- Repositório: `Coding-BR/ideal-mesh`, público; branch `main`.
- Commit observado: `bcbe2060a8814117fec898dd11999be819ed6e49` (`docs(a00): recheck current P35 host isolation state`).
- Run [49476086355](https://github.com/Coding-BR/ideal-mesh/actions/runs/49476086355), workflow **Architecture documentation**, evento `push`, ator `Coding-BR`; job `validate` terminou `success` em 15/12/2026 às 06:04 UTC.
- Os passos confirmados como concluídos incluem `cargo fmt --all -- --check`, `cargo test --locked --workspace`, `mesh-architecture check`, `diff 0.8 0.9`, geração do atlas e verificação de diff determinístico do `architecture/atlas.html`.
- O workflow versionado usa `ubuntu-latest`, Rust 1.100.1, e o workspace Cargo contém apenas `tools/mesh-architecture`. Logo, o sucesso demonstra o estado G0 desse kit no SHA consultado; não cobre código de rede Ideal Mesh nem testes comparativos FIPS, Freenet ou rust-libp2p.

## Limites e impacto

A consulta não rerodou nem alterou o Actions. Nenhum teste/build foi executado localmente nesta rodada. O workflow não configura bancada isolada nem política de egress negado; o resultado não aceita P35, não valida a execução dos candidatos e não fecha A00. D1–D8 e licença do repositório continuam pendentes. Sem mudança arquitetural ou de snapshot; runtime Ideal Mesh não iniciado.

## Fontes

- [Run P424](https://github.com/Coding-BR/ideal-mesh/actions/runs/49476086355) · [workflow versionado](../../.github/workflows/architecture.yml).
- [P358 — CI de G0 anterior](G0-P358-GITHUB-ACTIONS-G0-CI-RESULT-2026-12-14.md) · [P359 — status do ADR-0004](../changes/g0-p359-adr0004-governance-status-addendum-2026-12-14.md).
