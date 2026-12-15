# A00 P480 — integração sintética entre produtores e revisor P35

- **Objetivo** — verificar que os relatórios reais de `bundle preflight` e `dedicated-review` são consumidos por `run-review` com os hashes correspondentes.
- **Escopo** — teste de integração Rust com mídia, observações, plano e recibo sintéticos. O plano é somente dado de entrada e seus comandos não são executados.
- **Riscos** — os dados sintéticos não comprovam identidade física, autorização ou execução de candidatos. Os relatórios devem manter `lab_acceptance=not_assessed`.
- **Interfaces** — comandos existentes e schemas 1 e 2, sem mudança de contrato.
- **Aceite** — verificar consistência e cobertura declarada, rejeição de alteração de mídia ou relatório e propagação de uma etapa declarada como falha.
- **Reversão** — remover o teste e este registro. Sem efeito em execução ou rede.
- **Arquitetura** — sem mudança de arquitetura.
- **Verificação local** — o teste de integração e `cargo test --locked --workspace` passaram em Linux. Os testes de namespaces e ARM32 permanecem ignorados na execução comum e têm fluxos específicos de CI.
