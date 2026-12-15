# A00 P426 — inventário read-only de alternativas locais para P35

Data: 15/12/2026. **Consulta somente de leitura; não elevei privilégios nem iniciei VM, sandbox, contêiner ou candidato.**

## Objetivo, escopo e aceite

- **Objetivo:** procurar uma alternativa local instalada ao Docker Desktop que possa hospedar uma bancada descartável P35.
- **Escopo:** disponibilidade de `Get-VM`, VBoxManage, VMware `vmrun`, QEMU, Multipass e Windows Sandbox no PATH; registro de instalação dos produtos comuns; presença do executável Windows Sandbox.
- **Risco:** concluir que não existe nenhuma VM no host só porque não há CLI no PATH, ou considerar `HyperVisorPresent` prova de um laboratório isolado.
- **Aceite:** localizar uma VM/sandbox dedicada e demonstrar política efetiva de egress negado antes de executar qualquer candidato. A consulta não atende a esse critério.

## Estado observado

- `Get-Command` não encontrou `Get-VM`, `VBoxManage.exe`, `vmrun.exe`, `qemu-system-x86_64.exe`, `multipass.exe` ou `WindowsSandbox.exe`.
- O caminho conhecido `System32\WindowsSandbox.exe` não existe. Nas chaves padrão de desinstalação pesquisadas, somente Docker Desktop apareceu entre esses produtos; não encontrei registro de VirtualBox, VMware Workstation, QEMU ou Multipass.
- O P424 já havia confirmado que o único distro WSL é `docker-desktop`, o contexto é `desktop-linux` e o daemon atende outros projetos. Portanto, não apareceu uma alternativa local separada e pronta para uso.

Este inventário não prova que nenhuma VM portátil, externa ou gerenciada por outra ferramenta exista; a consulta de recursos opcionais do Windows e o enumerador Hyper-V continuam indisponíveis sem privilégios adicionais. Ele também não demonstra isolamento de rede. P343/P340 descrevem a camada Hyper-V/WSL como não configurada para provar bloqueio; P424 observa que os perfis do Windows Firewall têm `DefaultOutboundAction=Allow` e logging desativado. São camadas diferentes, e nenhuma das leituras prova por si só a decisão efetiva de egress do backend Docker.

## Decisão para P35

P35 continua **não aceito**. O host não apresentou um runtime local alternativo identificável e dedicado; Docker Desktop segue compartilhado. A próxima etapa depende de haver um laboratório/VM descartável disponível e de provar seus mounts e controles de saída antes da execução. Nenhum software foi instalado, nenhuma configuração do host/firewall foi alterada, e candidato, build, teste ou sonda de rede não foram executados.

Sem alteração de arquitetura, SPEC, ADR, pin ou seleção. Gate A00 continua pendente.

## Fontes locais

- [P343 — inventário anterior](A00-P343-P35-LOCAL-ISOLATION-INVENTORY-2026-12-14.md) · [P424 — Docker Desktop e firewall atuais](A00-P424-P35-DOCKER-DESKTOP-CURRENT-STATE-RECHECK-2026-12-15.md) · [P409 — gates A00](A00-P409-PRIORITY-CANDIDATES-GATE-READINESS-REBASELINE-2026-12-15.md).
- [P340 — firewall Hyper-V/WSL](A00-P340-P35-WSL-HYPERV-EGRESS-CHECK-2026-12-14.md) · [P381 — contenção proposta para Docker](A00-P381-DOCKER-INTERNAL-NETWORK-P35-CONTAINMENT-REVIEW-2026-12-14.md).
