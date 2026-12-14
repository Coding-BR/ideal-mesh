# A00 P341 — regra Windows de bloqueio e reconciliação do egress P35

Data: 14/12/2026. **Revisão read-only de regras efetivas e estado de logging; sem conexão de teste, alteração de firewall ou execução de candidato.**

## Objetivo, escopo e aceite

- **Objetivo:** reconciliar o bloqueio amplo do Windows Firewall com o push GitHub observado e determinar se a política basta para aceitar Docker/WSL como ambiente P35.
- **Escopo:** perfil de rede ativo, regras de saída `Block` em `ActiveStore`, filtros de aplicação/endereço/porta, estado de logging e processos Docker/WSL presentes.
- **Risco:** tratar uma regra configurada como prova de que determinado fluxo foi bloqueado, ou ignorar uma observação de tráfego que contradiz a política aparente.
- **Aceite:** aceitar a camada somente se a regra efetiva, o caminho do processo e evidência observável concordarem. Esse critério não foi satisfeito.

## Estado observado

- `Get-NetConnectionProfile` mostra interface `Ethernet`, perfil `Public` e status de conectividade `Internet` para IPv4 e IPv6. Os três perfis Windows estão habilitados; o padrão global de saída é `Allow`.
- Há três regras Windows habilitadas de saída `Block`. Duas restringem loopback por TCP/UDP. A terceira, `codex_sandbox_offline_block_outbound`, tem `Profile=Any`, filtro `Program=Any`, serviço não especificado, protocolo e portas remotas `Any`, e endereços remotos cobrindo IPv4/IPv6 externos exceto loopback. Sua origem é `PersistentStore`, `PrimaryStatus=OK` e `EnforcementStatus` inclui `Enforced` e `ProfileInactive`.
- O processo `com.docker.backend.exe` está ativo. O filtro de aplicação da regra é `Any`, sem exclusão nominal do executável; isso não prova que pacotes originados no kernel WSL2 sejam classificados por essa regra como tráfego desse processo.
- Nos três perfis, `LogAllowed=False` e `LogBlocked=False`. A consulta atual não fornece log de conexão para associar uma tentativa ao processo ou ao resultado do filtro.
- O push autorizado para `Coding-BR/ideal-mesh` teve sucesso em P340. Esse é um resultado de acesso ao GitHub, mas o caminho de rede e a camada que processou o fluxo não foram capturados. Ele contradiz a leitura simplista de que a regra acima impediu todo e qualquer egress do ambiente.

A documentação Microsoft afirma que regras explícitas `Block` têm precedência sobre regras conflitantes `Allow` e que a mesma precedência se aplica a tráfego de saída. Também explica que logs de conexões permitidas ou bloqueadas dependem de logging habilitado. As regras e o status lidos são evidência de política configurada/relatada pelo firewall; o push é evidência de um caminho que alcançou GitHub. Sem logs, telemetria WFP ou identificação do caminho, não se deve concluir que o tráfego do backend Docker foi bloqueado ou que contornou a regra. [Precedência das regras do Windows Firewall](https://learn.microsoft.com/windows/security/operating-system-security/network-security/windows-firewall/rules) · [Logging do Windows Firewall](https://learn.microsoft.com/en-us/windows/security/threat-protection/windows-firewall/configure-the-windows-firewall-log).

## Decisão para P35

A regra ampla é um controle configurado relevante, mas o conflito entre `Enforced` e o push observado, aliado à falta de logs e à rota WSL2 não identificada, impede aceitar o host/backend como ambiente com egress negado. P35 permanece **não aceito**. Não habilitei logging, não alterei firewall e não fiz sonda de rede. Uma rodada futura deve usar laboratório cujo caminho de egress seja verificável por controle/telemetria previamente revisados ou uma VM isolada com política demonstrável.

Sem candidato, contêiner, build, teste ou tráfego de validação executado. Gate A00 continua pendente.
