# A00 P207 — rastreabilidade normativa do anti-replay

- **Objetivo e escopo:** mapear as exigências anti-replay já vigentes até condições de aceite verificáveis para G1, considerando P13 e os achados ARM32 P205/P206.
- **Mudança:** criado o relatório [A00-P207](../analysis/A00-P207-ANTIREPLAY-NORMATIVE-REQUIREMENTS-CROSSWALK-2026-12-13.md). Ele demonstra que SECURITY e SPEC v0.7 exigem rejeição de replay/teste em M1, mas v0.8/v0.9 não definem janela, counter, epochs, concorrência ou casos negativos como gate explícito de G1. Propõe critérios para revisão humana sem mudar a norma.
- **Limites:** leitura documental; nenhuma especificação, arquitetura, dependência ou código foi alterado; sem seleção, nota, build ou teste. O runtime Ideal Mesh ainda não existe.
- **Arquivos/índices:** relatório P207, este registro, `CHANGELOG.md`, `docs/analysis/A00-P13-IDENTITY-AUTH-REQUIREMENTS-MAP-2026-12-11.md`, `docs/audit/ETAPA-00.md`, `docs/audit/MATRIZ.md` e `docs/audit/CANDIDATOS.md`.
