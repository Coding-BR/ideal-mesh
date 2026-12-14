# A00 P340 — Hyper-V Firewall do WSL e egress P35

Data: 14/12/2026. **Consulta read-only da política efetiva do Hyper-V Firewall e do backend Docker/WSL; sem sonda de rede, alteração de política, contêiner ou candidato.**

## Objetivo, escopo e aceite

- **Objetivo:** verificar se a camada Hyper-V Firewall aplicada às distribuições WSL impede saída de rede para o backend Docker ativo.
- **Escopo:** `Get-NetFirewallHyperVVMCreator`, `Get-NetFirewallHyperVVMSetting -PolicyStore ActiveStore`, perfis e regras para o creator ID do WSL; estado atual de WSL e Docker Desktop.
- **Risco:** confundir política configurada com conectividade observada, ou aceitar o host por causa de uma única camada de firewall.
- **Aceite:** somente considerar esta camada como bloqueio se a política efetiva do creator ID WSL bloquear e não houver regras de saída permissivas. O critério não foi satisfeito.

## Estado observado

- `wsl --status` informa WSL 2 e distribuição padrão `docker-desktop`. O contexto ativo é `desktop-linux`; Docker Client/Server estão em `29.6.2`, com kernel `6.18.33.2-microsoft-standard-WSL2` e arquitetura `x86_64`.
- `Get-NetFirewallHyperVVMCreator` identifica `{40E0AC32-46A5-438A-A0B2-2B479E8F2E90}` como WSL, coincidindo com o GUID documentado pela Microsoft.
- No `ActiveStore`, Hyper-V Firewall está habilitado para esse creator ID. Nos perfis Domain, Private e Public, a ação padrão de entrada é `Block` e a ação padrão de saída é `Allow`; `LoopbackEnabled=True` e `AllowHostPolicyMerge=True`.
- A enumeração encontrou 10 regras WSL: seis regras default do serviço de firewall (três de entrada e três de saída) e quatro regras WSL Core de entrada para ICMPv4, ICMPv6 e mDNS. As três regras de saída estão habilitadas, aceitam qualquer protocolo/endereço/porta nos respectivos perfis e têm ação `Allow`. Nenhuma regra explícita de saída `Block` apareceu nessa enumeração.

A documentação da Microsoft confirma que o GUID corresponde ao WSL, que `ActiveStore` representa as configurações aplicadas e que `DefaultOutboundAction` define a ação final padrão. Portanto, a configuração observada do Hyper-V Firewall para WSL **não** demonstra bloqueio de egress. Isso não é uma tentativa de conexão e não prova, isoladamente, que um processo específico alcança a Internet: políticas de processo no host, VPN, proxy ou outros controles podem alterar o resultado. [Firewall Hyper-V da Microsoft](https://learn.microsoft.com/windows/security/operating-system-security/network-security/windows-firewall/hyper-v-firewall).

Docker Desktop confirma que, no backend WSL 2, a rede é encaminhada pela camada WSL e que existem controles de rede no host/backend; esse comportamento não transforma uma regra padrão `Allow` em isolamento. O uso de `--network none` continua uma opção para isolar o namespace de um contêiner, mas não foi iniciado nem validado nesta consulta. [Rede Docker Desktop](https://docs.docker.com/desktop/features/networking/) · [Backend WSL 2](https://docs.docker.com/desktop/features/wsl/).

## Decisão para P35

A camada Hyper-V Firewall observada não pode ser contabilizada como negação de saída para Docker/WSL. P309 continua correto em manter o host **não aceito**: a política efetiva de processo/backend e o caminho de rede permanecem sem prova coerente. Para P35, usar um ambiente descartável cuja regra de saída bloqueada seja verificável, ou preparar e revisar controles explícitos para o backend antes de qualquer execução; não alterar o firewall neste trabalho.

P340 melhora o inventário de ambiente, sem fechar o critério de isolamento. Nenhum candidato, build, teste ou sonda de rede foi iniciado. Gate A00 e aceite P35 permanecem pendentes.
