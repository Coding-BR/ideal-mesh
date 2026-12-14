# Registro de mudança — regra Windows de bloqueio e egress P35 (P341)

- **Data:** 14/12/2026.
- **Objetivo:** determinar se a regra Windows ampla de saída permite aceitar Docker/WSL como ambiente P35.
- **Escopo:** perfil ativo, regras `Block` em `ActiveStore`, filtros de aplicação/endereço/porta, processos ativos e logging.
- **Resultado:** há regra `Block` habilitada para qualquer programa, qualquer protocolo/porta e endereços externos; o status inclui `Enforced`. O perfil `Public` está ativo. Contudo, o push para GitHub foi observado com sucesso, o caminho não foi identificado e logging de conexões bloqueadas/permitidas está desativado.
- **Decisão:** não aceitar o host com base somente na regra; a observação de push conflita com a leitura simplista do bloqueio, e não há evidência por processo/fluxo para reconciliar. Nenhuma política foi alterada nem conexão de teste iniciada.
- **Fontes:** [relatório P341](../analysis/A00-P341-P35-WINDOWS-FIREWALL-BLOCK-RULE-RECONCILIATION-2026-12-14.md), [precedência de regras Microsoft](https://learn.microsoft.com/windows/security/operating-system-security/network-security/windows-firewall/rules), [logging Microsoft](https://learn.microsoft.com/en-us/windows/security/threat-protection/windows-firewall/configure-the-windows-firewall-log).
- **Verificações:** cmdlets read-only para perfil/regras/processos e `git diff --check`. Sem candidato, sonda, contêiner, build ou teste.
- **Arquitetura:** sem mudança; sem código, dependência, snapshot ou ADR. P35 e Gate A00 permanecem pendentes.
