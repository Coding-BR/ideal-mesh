# A00 P343 — inventário local de opções de isolamento para P35

Data: 14/12/2026. **Inventário read-only; nenhuma VM, sandbox ou contêiner foi iniciado ou configurado.**

## Objetivo, escopo e aceite

- **Objetivo:** verificar se já existe neste host uma alternativa local observável ao backend Docker/WSL para preparar o laboratório P35.
- **Escopo:** identificação básica do Windows/hypervisor, distribuições WSL, módulo PowerShell Hyper-V e estado de recursos Windows opcionais.
- **Risco:** tratar hypervisor presente ou um nome de distribuição como prova de isolamento de egress.
- **Aceite:** identificar uma VM/laboratório disponível e demonstrar estado de isolamento verificável antes de executar candidato. O inventário não satisfez esse critério.

## Estado observado

- `Get-ComputerInfo` reporta `Windows 10 Pro` e `HyperVisorPresent=True`. Isso indica hypervisor presente, mas não identifica o produto/VM nem sua política de rede.
- `wsl --list --verbose` lista somente `docker-desktop`, em execução, versão 2; não apareceu distribuição Linux de usuário separada para o laboratório.
- O módulo PowerShell `Hyper-V` não está instalado/disponível para esta sessão, portanto não foi possível enumerar VMs com `Get-VM`.
- `Get-WindowsOptionalFeature -Online` para `Containers-DisposableClientVM`, `Microsoft-Hyper-V-All`, `Microsoft-Windows-Subsystem-Linux` e `VirtualMachinePlatform` retornou que a operação requer elevação. O estado desses recursos, inclusive Windows Sandbox, permanece desconhecido.

## Decisão para P35

O inventário não encontrou uma alternativa local comprovadamente isolada. Hypervisor ativo, isoladamente, não comprova que Windows Sandbox ou uma VM apropriada esteja instalada, nem que qualquer backend bloqueie egress. O único distro WSL listado é o backend Docker já não aceito em P340/P341; P35 continua **não aceito**.

Não elevei privilégios, instalei módulo/recurso, iniciei VM/sandbox/contêiner, mudei rede ou firewall, nem executei candidato, build ou teste. Uma próxima verificação depende de leitura autorizada do estado dos recursos/VMs ou de laboratório descartável cuja política de egress seja demonstrável antes da execução. Gate A00 continua pendente.
