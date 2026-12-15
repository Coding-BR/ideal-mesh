# A00 P490 — cobertura FIP-04 nos recibos

- **Objetivo** — impedir que um recibo FIPS com cobertura declarada incompleta informe todos os casos P292 como passados.
- **Escopo** — revisor Rust de recibos e documentação do schema. O caso FIP-04 consta no adendo P379 do plano P292.
- **Riscos** — consumidores de relatórios schema 2 podem receber estado agregado `incomplete` para FIPS. A associação de etapas continua exigindo revisão independente.
- **Interfaces** — planos e recibos schema 3 exigem FIP-04 para FIPS. Schema 2 permanece legível e identifica a cobertura ausente. Schema 1 continua sem avaliação de casos.
- **Aceite** — testar casos ausentes, desconhecidos, falhos e incompletos, além da leitura dos schemas anteriores.
- **Arquitetura** — mudança limitada ao formato da ferramenta de revisão. A00 e P35 continuam pendentes.
- **Reversão** — restaurar o revisor anterior e revisar os recibos schema 3 com ferramenta compatível.

- **Verificação** — formatação, Clippy estrito, testes do workspace e nove snapshots passaram em Linux. Os testes cobrem a leitura schema 2, a exigência FIP-04 no schema 3 e etapas ausentes ou falhas. Testes ARM32 e de namespaces permanecem ignorados na suíte padrão. Nenhum candidato foi executado.
