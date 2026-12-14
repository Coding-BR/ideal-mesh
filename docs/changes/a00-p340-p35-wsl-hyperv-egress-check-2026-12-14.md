# Registro de mudança — Hyper-V Firewall do WSL e egress P35 (P340)

- **Data:** 14/12/2026.
- **Objetivo:** verificar se a política Hyper-V do WSL bloqueia a saída de rede do backend Docker ativo.
- **Escopo:** inspeção read-only de `ActiveStore`, creator ID WSL, regras, estado WSL/Docker Desktop e documentação oficial.
- **Resultado:** WSL Hyper-V Firewall está habilitado, mas saída padrão é `Allow` nos três perfis. As três regras default de saída também permitem qualquer protocolo/endereço/porta; nenhuma regra de saída `Block` apareceu para WSL.
- **Decisão:** esta camada não satisfaz o requisito de egress bloqueado. P35 permanece sem host aceito; não inferir conectividade efetiva somente desta política, nem inferir isolamento do contêiner.
- **Evidência:** [relatório P340](../analysis/A00-P340-P35-WSL-HYPERV-EGRESS-CHECK-2026-12-14.md), [documentação Microsoft](https://learn.microsoft.com/windows/security/operating-system-security/network-security/windows-firewall/hyper-v-firewall), [rede Docker Desktop](https://docs.docker.com/desktop/features/networking/).
- **Verificações:** consulta de cmdlets em `ActiveStore`, identificação do creator ID e leitura do contexto Docker/WSL; `git diff --check`. Sem alteração de firewall, sonda de rede, contêiner, candidato, build ou teste.
- **Arquitetura:** sem mudança; sem código, dependência, snapshot ou ADR.
