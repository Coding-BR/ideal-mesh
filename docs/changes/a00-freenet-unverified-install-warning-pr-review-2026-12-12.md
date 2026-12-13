# Registro de alteração — A00 P193

- **Data:** 12/12/2026 (America/Sao_Paulo; consulta após 00:00 UTC de 13/12).
- **Objetivo:** reavaliar a PR Freenet #6829 após o novo head `cb16e61` e determinar se fecha P149.
- **Escopo:** dois commits da PR, comportamento do fallback de assinatura, testes de publicação e workflow de release na base `825ee447`. Leitura estática; nenhum teste, script ou build upstream foi executado.
- **Resultado:** PR segue aberta. Avisos deixam explícito que o manifest não foi autenticado, mas ausência/falha de download de `.sig` e falta de `.sshsig`/verificador ainda permitem instalar. O gate de release já exige `.sshsig`; o segundo commit restaura testes que o primeiro havia removido. Status final dos checks não confirmado.
- **Decisão:** P149 segue aberto; transparência não autentica os artefatos. Exigir decisão explícita para releases antigas e fallback seguro, além de rollout comprovado. Sem nota, adoção ou mudança arquitetural; matriz N/D e Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** [A00-P193-FREENET-UNVERIFIED-INSTALL-WARNING-PR-REVIEW-2026-12-12.md](../analysis/A00-P193-FREENET-UNVERIFIED-INSTALL-WARNING-PR-REVIEW-2026-12-12.md).
