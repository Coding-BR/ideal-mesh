# G0 P481 — análise estática do workspace

- **Objetivo** — verificar todo o código próprio e seus testes com Clippy, tratando avisos como erros na CI.
- **Escopo** — correções locais de estilo e organização de parâmetros nas ferramentas Rust. Preservar a lógica dos verificadores e os formatos de saída.
- **Riscos** — alterações em fluxos de revisão de evidência exigem testes positivos e negativos. O resultado não valida candidatos externos nem o laboratório P35.
- **Interfaces** — comandos e schemas existentes. A CI passa a executar `cargo clippy --locked --workspace --all-targets -- -D warnings`.
- **Aceite** — Clippy estrito, formatação e testes do workspace aprovados. Manter a execução dos testes Linux específicos nos fluxos existentes.
- **Reversão** — reverter as correções e a etapa de CI deste incremento.
- **Arquitetura** — sem mudança de arquitetura.
- **Verificação local** — Clippy estrito, formatação e testes do workspace passaram em Linux. Um teste sintético fixa a ordem e o escape do relatório CSV. Os ensaios especiais de namespaces e ARM32 seguem nos jobs próprios.
