# Registro de mudança — inventário de isolamento local P35 (P343)

- **Data:** 14/12/2026.
- **Objetivo:** procurar alternativa local verificável ao backend Docker/WSL para o laboratório P35.
- **Escopo:** estado básico do Windows/hypervisor, lista WSL, módulo Hyper-V e recursos Windows opcionais.
- **Resultado:** hypervisor presente; WSL lista somente `docker-desktop` versão 2; módulo PowerShell Hyper-V indisponível; consultas dos recursos Windows exigem elevação. O estado de Windows Sandbox e VMs instaladas não foi determinado.
- **Decisão:** nenhuma alternativa local foi aceita como isolada. P35 permanece pendente; não elevar privilégios, instalar recursos, iniciar VM ou alterar rede.
- **Fontes:** [relatório P343](../analysis/A00-P343-P35-LOCAL-ISOLATION-INVENTORY-2026-12-14.md), saídas read-only locais de `Get-ComputerInfo`, `wsl --list --verbose`, consulta de módulo e `Get-WindowsOptionalFeature`.
- **Verificações:** inventário somente de leitura. Sem sonda de rede, candidato, contêiner, build ou teste.
- **Arquitetura:** sem mudança; sem código, dependência, snapshot ou ADR. Gate A00 permanece pendente.
