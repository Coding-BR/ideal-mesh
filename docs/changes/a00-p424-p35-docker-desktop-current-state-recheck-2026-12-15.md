# Registro A00 P424 — estado atual do Docker Desktop para P35

Data: 15/12/2026.

- **Objetivo:** confirmar se o host/backend observado agora atende ao critério de bancada descartável P35.
- **Escopo:** consultas read-only a WSL, contexto/inventário Docker, perfil do Windows Firewall e estado do Git local/remoto.
- **Resultado:** apenas `docker-desktop` WSL2 e contexto `desktop-linux`; o daemon contém outros contêineres ativos; os padrões outbound dos perfis Firewall são `Allow` e o logging aparece desligado. O egress não ficou demonstrado como bloqueado.
- **Limite:** os metadados consultados não identificam decisão WFP por fluxo nem provam ausência/presença de trânsito por um caminho específico. Nenhuma mudança ou execução foi feita.
- **Impacto:** P35 não aceito; D1–D8, A00 e seleção continuam pendentes. Arquitetura sem mudança.

[Análise P424](../analysis/A00-P424-P35-DOCKER-DESKTOP-CURRENT-STATE-RECHECK-2026-12-15.md) · [P343](../analysis/A00-P343-P35-LOCAL-ISOLATION-INVENTORY-2026-12-14.md) · [P409](../analysis/A00-P409-PRIORITY-CANDIDATES-GATE-READINESS-REBASELINE-2026-12-15.md).
