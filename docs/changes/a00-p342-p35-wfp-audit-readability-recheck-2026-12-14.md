# Registro de mudança — consulta da auditoria WFP para P35 (P342)

- **Data:** 14/12/2026.
- **Objetivo:** verificar se a auditoria WFP existente pode correlacionar a regra Windows com o push GitHub de P341.
- **Escopo:** lista de subcategorias AuditPol, consulta read-only da política e eventos Security 5156/5157 dos três dias anteriores.
- **Resultado:** os nomes localizados das subcategorias foram identificados, mas a leitura da política falhou com `0x00000522` por falta de privilégio. A consulta de eventos não encontrou 5156/5157 no período. A auditoria pode estar desabilitada ou os registros podem não estar disponíveis; a sessão não permite distinguir essas hipóteses.
- **Decisão:** telemetria inconclusiva; P35 segue não aceito. Não elevar privilégios, alterar políticas ou logs, nem iniciar tráfego.
- **Fontes:** [relatório P342](../analysis/A00-P342-P35-WFP-AUDIT-READABILITY-RECHECK-2026-12-14.md), [documentação Microsoft do evento 5156](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-5156), [subcategoria Audit Filtering Platform Connection](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/audit-filtering-platform-connection), [documentação do evento 5157](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-5157).
- **Verificações:** `auditpol /list` e consultas `/get` read-only; `Get-WinEvent` limitado ao log Security, IDs 5156/5157 e três dias; `git diff --check`. Sem teste de rede, candidato, contêiner, build ou teste de software.
- **Arquitetura:** sem mudança; sem código, dependência, snapshot ou ADR. Gate A00 permanece pendente.
