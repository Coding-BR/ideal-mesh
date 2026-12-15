# Registro A00 P437 — compatibilidade das evidências P35

Data: 15/12/2026.

- **Objetivo:** impedir que a revisão P35 considere uma observação antiga como evidência da validação de sub-redes P436.
- **Escopo:** versionar os relatórios do observador e da revisão offline. O manifesto e as sondas permanecem na versão 1.
- **Riscos:** relatórios antigos precisarão ser recolhidos. O schema declarado pode ser falsificado e não autentica a origem da evidência.
- **Interfaces:** saída JSON de `observe` e `review`, consumidor offline, testes e smoke test da CI.
- **Aceite:** gerar observações e revisões na versão 2, sinalizar observações antigas ou desconhecidas para revisão e preservar `lab_acceptance=not_assessed`.
- **Arquitetura:** sem mudança de arquitetura ou snapshots do protocolo. A compatibilidade da ferramenta é registrada no ADR-0006.
