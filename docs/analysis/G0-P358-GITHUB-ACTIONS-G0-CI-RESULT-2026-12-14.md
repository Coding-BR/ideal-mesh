# G0 P358 — resultado do GitHub Actions no commit P357

Data: 14/12/2026. **Rechecagem do CI do repositório de governança; não valida nem aprova candidatos A00.**

## Execução consultada

- Commit testado: `be90184f1f34024fc4b1cb1cd44f2c676be7739d` (`docs: recheck libp2p features in Linux container`), que era `origin/main` durante a consulta.
- Workflow: `Architecture documentation`, evento `push`, job `validate`, run [49392064878](https://github.com/Coding-BR/ideal-mesh/actions/runs/49392064878), concluído em 14/12/2026 às 21:03:14 UTC com `success`.
- Ambiente declarado no workflow: `ubuntu-latest`, toolchain Rust `1.100.1`; `actions/checkout` usa o commit fixo `3d3c42e5aac5ba805825da76410c181273ba90b1` (v7.0.1).
- A etapa `cargo test --locked --workspace` compilou `mesh-architecture 0.9.0` e concluiu **6 testes aprovados, 0 falhas, 0 ignorados**. O job também passou por `cargo fmt --all -- --check`, `cargo run --locked -p mesh-architecture -- check` (9 snapshots estruturalmente válidos), `diff 0.8 0.9`, geração do atlas e `git diff --exit-code -- architecture/atlas.html`.
- O log mostra atualização do índice e download de crates; portanto, esta execução não foi offline nem uma validação da política de egress P35.

## Interpretação e limites

Isto fornece evidência Linux de G0 para a ferramenta de governança naquele SHA e cobre seus seis testes unitários atuais. Não valida código dos candidatos FIPS, Freenet ou rust-libp2p, suites de interoperabilidade, ARM32, segurança de rede, egress bloqueado, benchmark ou revisão humana. P35, seleção de candidato, P292 e Gate A00 continuam pendentes. Nenhum requisito de produto ou resultado A00 foi alterado.

A consulta foi somente leitura: não iniciou workflow nem executou testes nesta máquina. O run e seus logs públicos são a fonte do resultado. Não foi produzido artefato de build independente ou recibo de candidato.

## Impacto no projeto

Sem mudanças de código, dependências, arquitetura ou snapshot. Este registro complementa o P338: o workflow já estava publicado; P358 agora registra uma execução concluída no SHA P357. A descrição antiga do P338 permanece válida para a consulta daquele relatório.
