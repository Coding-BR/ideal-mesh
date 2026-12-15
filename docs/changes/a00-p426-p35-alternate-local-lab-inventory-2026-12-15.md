# Registro A00 P426 — alternativas locais ao Docker Desktop para P35

Data: 15/12/2026.

- **Objetivo:** verificar por leitura se há um provedor local alternativo instalado para hospedar uma bancada P35 descartável.
- **Escopo:** comandos conhecidos, registro de instalação e caminho do executável Windows Sandbox.
- **Resultado:** Hyper-V PowerShell cmdlets, VirtualBox, VMware, QEMU, Multipass e Windows Sandbox não foram encontrados; apenas Docker Desktop apareceu entre os produtos pesquisados. P424 mostra que esse daemon é compartilhado e não comprova egress bloqueado.
- **Limites:** aplicativos portáteis/externos não são excluídos; recursos Windows opcionais não foram consultados com elevação. Nenhum ambiente ou candidato foi iniciado.
- **Impacto:** P35 continua não aceito; nenhuma mudança de arquitetura, host, firewall ou seleção.

[Análise P426](../analysis/A00-P426-P35-ALTERNATE-LOCAL-LAB-INVENTORY-2026-12-15.md) · [P343](../analysis/A00-P343-P35-LOCAL-ISOLATION-INVENTORY-2026-12-14.md) · [P424](../analysis/A00-P424-P35-DOCKER-DESKTOP-CURRENT-STATE-RECHECK-2026-12-15.md).
