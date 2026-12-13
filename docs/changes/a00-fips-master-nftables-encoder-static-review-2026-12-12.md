# A00 P197 — revisão estática do serializador nftables

- **Objetivo e escopo:** comparar a codificação de objetos e expressões nftables no FIPS `master` `f89d36765d0e2acf028aea2e5a82481036c13052` com a UAPI e o kernel Linux `3f7938b1aec7f06d5b23adca83e4542fcf027001`.
- **Mudança:** criado o relatório [A00-P197](../analysis/A00-P197-FIPS-MASTER-NFTABLES-ENCODER-STATIC-REVIEW-2026-12-12.md), com o caminho de envio, atributos, expressões, máscara `ct state` e política do atributo de tipo da chain.
- **Efeito:** não foi encontrada divergência de serialização no escopo revisado. A máscara em bytes nativos corresponde ao registrador `u32` no kernel consultado; a política efetiva aceita o tipo de chain sem NUL nesse snapshot, apesar do comentário da UAPI.
- **Limites:** análise estática; sem build, testes, kernel de laboratório ou tráfego. Compatibilidade de versões de deployment não identificada. A hipótese de injeção de ACK por usuário sem privilégios permanece delimitada por P166.
- **Arquivos/índices:** relatório P197, este registro, `CHANGELOG.md`, `docs/audit/ETAPA-00.md`, `docs/audit/MATRIZ.md`, `docs/audit/CANDIDATOS.md` e `docs/audit/FICHA-FIPS.md`.
- **Arquitetura:** sem mudança; ADRs e snapshots mantidos.
