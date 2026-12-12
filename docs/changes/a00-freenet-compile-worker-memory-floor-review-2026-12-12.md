# A00 P172 — revisão do piso de memória do compile worker

- **Data:** 12/12/2026
- **Objetivo:** revisar o PR Freenet #6776 na release v0.2.177.
- **Escopo:** piso de `RLIMIT_DATA` por threads, admissão pelo headroom do serviço, sincronização do limite do worker, probe de startup e evidência por arquitetura; fonte fixada em `725d894a545d5c80abed12f53253413d800f336f`.
- **Resultado:** o piso mínimo para iniciar worker é 624/756/888/1.020 MiB para 1–4 threads; o teto fica em 1 GiB. Piso superior aumenta casos em que o probe de `enforce` falha e o node compila sem worker. O PR estima mínimos de 2,35–2,78 GiB de limite do serviço.
- **Limites:** números aarch64 são inferidos via qemu + offset x86; margem de 3T sobre a inferência é ~0,5%. Pool Rayon do processo principal lê a contagem separadamente; mudança de CPU entre setup e primeira compilação deixa questão estrutural sem reprodução.
- **Verificação:** leitura estática de código e testes-fonte, não executados. O PR declara testes, fmt, clippy e 23 checks; sem build ou reprodução local.
- **Decisão:** nenhuma nota ou dependência muda; matriz N/D e Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** [A00-P172-FREENET-COMPILE-WORKER-MEMORY-FLOOR-REVIEW-2026-12-12.md](../analysis/A00-P172-FREENET-COMPILE-WORKER-MEMORY-FLOOR-REVIEW-2026-12-12.md).
