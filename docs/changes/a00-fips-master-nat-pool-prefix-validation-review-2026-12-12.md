# A00 P200 — validação de prefixo na API NAT

- **Objetivo e escopo:** revisar a precondição do prefixo IPv6 usado em máscaras nftables no FIPS `master` `f89d36765d0e2acf028aea2e5a82481036c13052`.
- **Mudança:** criado o relatório [A00-P200](../analysis/A00-P200-FIPS-MASTER-NAT-POOL-PREFIX-VALIDATION-REVIEW-2026-12-12.md), comparando a validação da pool no binário ao construtor público `NatManager::new`.
- **Efeito:** o binário rejeita prefixos inválidos antes de criar o NAT; a API pública não valida a tupla por si, e uma chamada direta com `/0` alcança shift por 128 bits. Risco de robustez local para argumento inválido, sem efeito suportado ou remoto demonstrado.
- **Limites:** análise estática, sem build, testes ou chamada direta à API. Nenhuma nota muda.
- **Arquivos/índices:** relatório P200, este registro, `CHANGELOG.md`, `docs/audit/ETAPA-00.md`, `docs/audit/MATRIZ.md`, `docs/audit/CANDIDATOS.md` e `docs/audit/FICHA-FIPS.md`.
- **Arquitetura:** sem mudança; ADRs e snapshots mantidos.
