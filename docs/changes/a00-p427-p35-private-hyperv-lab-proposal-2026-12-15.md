# Registro A00 P427 — proposta de bancada privada Hyper-V

Data: 15/12/2026.

- **Objetivo:** tornar revisável uma alternativa ao Docker Desktop compartilhado para P35.
- **Escopo:** plano de duas VMs Linux x86_64, switch privado, mídias verificadas, preparação offline, evidências de isolamento, recibos e encerramento. ARM32 permanece perfil separado.
- **Riscos:** recurso Hyper-V e reinício podem afetar o host e Docker/WSL; a memória livre observada não comporta o orçamento proposto. Instalação, criação e remoção exigem autorização e conferência dos objetos dedicados.
- **Aceite:** autorização de preparação, recursos suficientes e prova concreta de isolamento e comunicação entre peers antes da execução de candidatos. A aceitação de P35 permanece pendente.
- **Impacto:** somente documentação; sem mudança de arquitetura, host, firewall, VM, dependências, candidato ou snapshot. Nenhum teste ou build foi executado.

[Plano P427](../analysis/A00-P427-P35-PRIVATE-HYPERV-LAB-PROPOSAL-2026-12-15.md) · [P426](../analysis/A00-P426-P35-ALTERNATE-LOCAL-LAB-INVENTORY-2026-12-15.md) · [P419](../analysis/A00-P419-G1-D1-D8-OWNER-REVIEW-PACKET-2026-12-15.md).
