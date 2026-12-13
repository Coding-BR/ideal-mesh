# A00 P196 — recuperação dos ticks conntrack em rajada

- **Objetivo e escopo:** verificar o comportamento do tick de 10 s no FIPS `master` `f89d36765d0e2acf028aea2e5a82481036c13052` quando a leitura conntrack excede seu período.
- **Mudança:** criado o relatório [A00-P196](../analysis/A00-P196-FIPS-MASTER-CONNTRACK-TICK-CATCHUP-REVIEW-2026-12-12.md), cruzando o loop do gateway, o leitor Netlink e a política padrão de ticks perdidos do Tokio `1.53.1`.
- **Efeito:** cada tick aguarda uma leitura completa; Tokio usa `Burst` por padrão, então ticks vencidos podem iniciar snapshots serializados sem intervalo enquanto o agendador alcança a agenda. Condicional a ciclo acima de 10 s; sem medição, reprodução ou impacto observado.
- **Limites:** análise estática, sem build/testes/runtime. P130 trata do custo do snapshot no release `v0.5.3`; P196 registra apenas o comportamento de catch-up no branch atual. Nenhuma nota ou decisão de adoção muda.
- **Arquivos/índices:** relatório P196, este registro, `CHANGELOG.md`, `docs/audit/ETAPA-00.md`, `docs/audit/MATRIZ.md`, `docs/audit/CANDIDATOS.md` e `docs/audit/FICHA-FIPS.md`.
- **Arquitetura:** sem mudança; ADRs e snapshots mantidos.
