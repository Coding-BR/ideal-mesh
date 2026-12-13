# A00 P208 — replay após eviction do cache de timestamps Veilid

- **Objetivo e escopo:** revisar o anti-replay do envelope Veilid `v0.5.8` e revalidar o mesmo recorte no `main` observado em `0ec4c66`.
- **Mudança:** criado o relatório [A00-P208](../analysis/A00-P208-VEILID-ENVELOPE-REPLAY-CACHE-EVICTION-REVIEW-2026-12-13.md). O cache por peer retém 1024 timestamps; sob volume, remove um timestamp que ainda está dentro da janela padrão de 10 s, permitindo que uma cópia assinada passe outra vez pelo filtro. O LRU de 16.384 peers também remove estado; o ramo de primeiro contato aceita sem checagem temporal.
- **Limites:** sem reprodução, build, teste ou rede. Só se conclui reaceitação no filtro de envelope; efeito RPC/aplicação não foi verificado. `v0.5.8` e `main` têm blobs idênticos nos cinco arquivos examinados. Nenhuma nota ou decisão de adoção.
- **Arquivos/índices:** relatório P208, este registro, `CHANGELOG.md`, `docs/audit/CANDIDATOS.md`, `docs/audit/ETAPA-00.md`, `docs/audit/MATRIZ.md`, `docs/audit/FICHA-VEILID.md` e `docs/analysis/A00-P13-IDENTITY-AUTH-REQUIREMENTS-MAP-2026-12-11.md`.
