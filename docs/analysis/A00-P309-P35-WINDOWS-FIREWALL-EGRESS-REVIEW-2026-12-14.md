# A00 P309 — evidência de egress do host Windows para P35

Data: 14/12/2026. **Inventário read-only de política local; sem alteração de firewall, sonda de rede, contêiner ou candidato.**

## Objetivo, escopo, riscos e aceite

- **Objetivo:** decidir se o host Windows pode ser aceito para a primeira rodada P35 com base na política de saída atualmente observável.
- **Escopo:** consulta a perfis e regras efetivas do Windows Firewall (`ActiveStore`), existência de `.wslconfig` e presença de configuração de proxy no ambiente/Git. Nenhuma tentativa adicional de conexão foi feita.
- **Interfaces afetadas:** documentação P35 e Etapa 00; nenhuma interface de código, snapshot ou regra de sistema.
- **Riscos e limites:** o inventário de regras não prova sua aplicação ao caminho de rede usado por cada processo. O envio autorizado do commit P308 ao GitHub teve sucesso nesta sessão, mas não determinou se houve túnel, proxy externo ao processo ou outro caminho de rede. Não inferir isolamento a partir do nome de uma regra.
- **Aceite:** aceitar o host apenas com política de egress efetiva e verificável no SO/VM/backend Docker, sem caminho alternativo de saída. Esse critério não foi demonstrado.

## Estado observado

- Os perfis `Domain`, `Private` e `Public` estão habilitados; todos exibem saída padrão `Allow` e entrada padrão `Block`.
- Há três regras de saída habilitadas chamadas `codex_sandbox_offline_block_*`. Duas restringem TCP/UDP para loopback; a terceira usa qualquer programa/protocolo e lista faixas IPv4/IPv6 externas como destino bloqueado. A presença e os filtros foram lidos, não alterados.
- Não existe `C:\Users\adria\.wslconfig`. A ausência desse arquivo não identifica, por si só, o modo de rede efetivo do WSL.
- Não há variáveis `HTTP_PROXY`/`HTTPS_PROXY`/`ALL_PROXY` no processo nem `http.proxy` do Git para `github.com`. O arquivo de configurações do Docker Desktop existe, mas a leitura das chaves de nível superior não revelou configuração de rede suficiente para concluir a política efetiva.
- Apesar das regras acima, `git push` para `https://github.com/Coding-BR/ideal-mesh.git` foi concluído durante a mesma sessão. Esse fato demonstra uma rota disponível ao GitHub; não identifica o caminho nem prova acesso geral à Internet. Não fiz uma sonda adicional.

## Decisão para P35

Os perfis de firewall, regras amplas de bloqueio e conectividade GitHub observada não formam evidência coerente de que o host/backend esteja sem egress. Pode haver diferenças de escopo, encaminhamento ou integração de rede, mas esta leitura não as resolve. Portanto, o host continua **não aceito** como bancada P35. Não alterar as regras existentes como parte deste registro.

A próxima preparação deve usar ambiente descartável cujo bloqueio efetivo de saída — incluindo backend Docker/VM e processos filhos — possa ser comprovado sem depender apenas de `CARGO_NET_OFFLINE` ou de nomes de regras. Nenhum candidato foi iniciado; nenhum teste, build ou medição de rede foi executado. Matriz segue N/D e Gate A00 PENDENTE.

## Rechecagem do Hyper-V Firewall WSL — P340, 14/12/2026

P340 identifica o creator ID WSL no `ActiveStore`: o firewall Hyper-V está habilitado, mas `DefaultOutboundAction` é `Allow` nos perfis Domain, Private e Public. As regras default de saída também permitem qualquer protocolo/endereço/porta; nenhuma regra explícita de saída `Block` apareceu para WSL. Isso confirma que essa camada não comprova egress negado para o backend Docker ativo. Não prova conectividade efetiva de um processo e não substitui a inspeção da política Windows/processo; o host continua não aceito. [Relatório P340](A00-P340-P35-WSL-HYPERV-EGRESS-CHECK-2026-12-14.md).

## Regra Windows ampla e logs — P341, 14/12/2026

P341 encontrou em `ActiveStore` uma regra Windows outbound `Block`, `Program=Any`, perfil `Any` e endereço remoto externo; o perfil de rede ativo é `Public` e o status da regra inclui `Enforced`. Ao mesmo tempo, o push autorizado ao GitHub teve sucesso e logging de conexões permitidas/bloqueadas está desativado. Sem identificação da rota nem log por fluxo, isso não prova que a regra tenha sido aplicada ao backend Docker ou que o tráfego a tenha contornado. O host P35 continua não aceito. [Relatório P341](A00-P341-P35-WINDOWS-FIREWALL-BLOCK-RULE-RECONCILIATION-2026-12-14.md).

## Auditoria WFP não legível pela sessão — P342, 14/12/2026

P342 identifica os nomes localizados das subcategorias WFP, mas `auditpol /get` retorna `0x00000522` por falta de privilégio. A consulta Security não encontrou eventos 5156/5157 nos três dias anteriores; sem leitura da política, isso não permite dizer se auditoria estava ativa nem correlacionar o push. P35 permanece sem aceite. [Relatório P342](A00-P342-P35-WFP-AUDIT-READABILITY-RECHECK-2026-12-14.md).

## Inventário de isolamento local — P343, 14/12/2026

P343 encontra hypervisor ativo, mas WSL só lista `docker-desktop`; o módulo Hyper-V não está disponível e consultar recursos Windows requer elevação. Não há outra VM ou Windows Sandbox verificada para aceitar como laboratório. P35 permanece não aceito. [Relatório P343](A00-P343-P35-LOCAL-ISOLATION-INVENTORY-2026-12-14.md).
