# A00 P204 — rechecagem de AAD do transcript Noise no FIPS `master`

- **Objetivo e escopo:** revalidar no FIPS `master` `f89d36765d0e2acf028aea2e5a82481036c13052` a evidência de P54, originalmente observada no release `v0.5.3`.
- **Mudança:** criado o relatório [A00-P204](../analysis/A00-P204-FIPS-MASTER-NOISE-TRANSCRIPT-AAD-RECHECK-2026-12-13.md), comparando a seção 5.2 Noise, os wrappers AEAD, o contrato de wire atual e referências a `handshake_hash()`.
- **Efeito:** AAD vazio persiste no handshake IK/XK e o README o declara invariante de wire; interoperabilidade direta com peers Noise conformes não deve ser presumida. Ao contrário do release, não foi localizado consumidor interno de produção do hash no `master`; o getter público permanece.
- **Limites:** leitura estática; sem build, testes, vetores, tráfego ou interoperabilidade. Nenhum bypass demonstrado. Sem escolha de protocolo ou aprovação de adoção.
- **Arquivos/índices:** relatório P204, este registro, `CHANGELOG.md`, `docs/audit/ETAPA-00.md`, `docs/audit/MATRIZ.md`, `docs/audit/CANDIDATOS.md` e `docs/audit/FICHA-FIPS.md`.
- **Arquitetura:** sem alteração; ADRs e snapshots mantidos.
