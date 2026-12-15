# Registro A00 P423 — notas provisórias FIPS v0.5.4 e P292

Data: 15/12/2026.

- **Objetivo:** cruzar as notas da branch FIPS `master` v0.5.4 com os critérios P292 e revalidar o estado público do release.
- **Escopo:** `git ls-remote` para branch/tags, página oficial de releases e leitura das notas em SHA imutável.
- **Resultado:** v0.5.4 continua provisório, sem tag encontrada; v0.5.3 ainda aparece como Latest. Replay de `msg1` de peering e custo de `msg2` forjado não substituem os critérios P292-FIP-01/02; as notas consultadas também não dão evidência para FIP-03.
- **Limites:** revisão somente das notas; sem diff de implementação, download, teste, build, benchmark ou execução de candidato. Não afirma correção nem ausência de correção no código.
- **Impacto:** pin, critérios, arquitetura, notas, seleção e status A00/P35 permanecem inalterados.

[Análise P423](../analysis/A00-P423-FIPS-V054-PROVISIONAL-NOTES-P292-CROSSWALK-2026-12-15.md) · [P292](../analysis/A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md) · [P420](../analysis/A00-P420-UPSTREAM-LATEST-RELEASE-PIN-RECHECK-2026-12-15.md).
