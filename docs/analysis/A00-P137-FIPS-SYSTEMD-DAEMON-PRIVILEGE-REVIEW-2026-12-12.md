# A00 P137 — identidade e capabilities dos serviços systemd FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** revisar a identidade efetiva e os limites de privilégio declarados nas unidades systemd do daemon FIPS e do gateway, incluindo as variantes Debian.

**Escopo:** FIPS v0.5.3 no commit f4a5b4a8e61e340e6be7551608109a5c399f8353; unidades fips e fips-gateway em packaging/systemd e packaging/debian, instalador, documentação de instalação e referências do código gateway a operações privilegiadas. Leitura estática. Nenhuma unidade instalada/ativada, capability, processo, comando de rede, build ou teste foi executado.

**Riscos do método:** as unidades empacotadas não revelam overrides/drop-ins do operador, políticas globais do host, capabilities efetivas após execução nem combinação de transportes habilitados. Não foi observada exploração ou comprometimento.

**Interfaces e impacto:** systemd → identidade/capabilities do processo → TUN/raw sockets, nftables, proxy NDP e subprocessos ip → configuração e control socket. Sem mudança de protocolo, arquitetura ou fonte upstream.

**Aceite:** comparar as unidades systemd/Debian, determinar o usuário padrão conforme o contrato systemd, identificar limites e hardening declarados, cruzar com a necessidade privilegiada documentada e separar risco de hardening de vulnerabilidade demonstrada.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Identidade do daemon | fips.service e sua cópia Debian não declaram User= nem Group=. O comentário da unidade diz que o daemon roda como root para TUN e raw sockets. | Para um serviço de sistema sem User=, o padrão documentado pelo systemd é root; a unidade não seleciona identidade dedicada. |
| Identidade do gateway | fips-gateway.service e sua cópia Debian também não declaram User= nem Group=. O comentário menciona CAP_NET_ADMIN para nftables e proxy NDP. | O unit não configura o processo como usuário sem privilégios com um conjunto explícito de capabilities. |
| Limites de capabilities | Nos quatro arquivos não aparecem CapabilityBoundingSet=, AmbientCapabilities=, NoNewPrivileges= ou SystemCallFilter=. | O unit não declara bounding set próprio; o systemd documenta que, sem CapabilityBoundingSet=, não limita o conjunto de capabilities do serviço. Políticas externas ao unit não foram verificadas. |
| Hardening presente e ausente | Os dois serviços declaram ProtectHome=yes, PrivateTmp=yes e ProtectKernelModules=yes; ambos declaram ProtectKernelTunables=no. Não declaram ProtectSystem= nem restrições de caminhos de escrita. | Há isolamento parcial, sem limitar por unit o acesso ao restante do filesystem ou os privilégios do processo. |
| Processo auxiliar | O gateway executa um shell em ExecStartPre para consultar fips0 com ip; src/gateway/net.rs também inicia ip para preparar/limpar rede. Esses comandos herdam a identidade do unit. | A identidade privilegiada alcança os subprocessos de preparação e rede. Não foram executados. |
| Pacote e grupos | O instalador cria o grupo de sistema fips para acesso ao control socket, mas não cria uma conta de serviço. A unidade principal é habilitada na instalação; gateway e firewall são opt-in. | O grupo fips é para controle local e não reduz a identidade do daemon. O gateway só fica exposto a essa configuração quando o operador o ativa. |
| Alternativa documentada | O guia menciona usuário de serviço e capabilities para BLE; a unidade não materializa essa identidade ou conjunto. O comentário do daemon cita TUN/raw e o do gateway cita CAP_NET_ADMIN, mas não há inventário completo de permissões por transport/configuração. | Existe uma pista de execução com menos privilégios, mas a fonte não prova que um conjunto mínimo específico cobre todos os perfis do daemon. |

As unidades Debian e systemd têm a mesma configuração de hardening e identidade; diferem nos caminhos dos binários e a unidade Debian do daemon adiciona ConditionPathExists. O pacote não define User/Group para nenhuma delas.

## Resultado e classificação

**As unidades padrão executam os daemons como root e não limitam as capabilities no próprio serviço.** A unidade do gateway explicita uma necessidade de CAP_NET_ADMIN, mas deixa sem configuração uma identidade não-root ou um bounding set; a unidade do daemon declara root para TUN/raw sockets e também não limita capabilities. Há hardening pontual, como PrivateTmp e ProtectHome, mas não um perfil de privilégio mínimo por serviço.

Isso é uma lacuna de hardening, não uma vulnerabilidade explorável demonstrada neste recorte. Se um erro independente permitir execução arbitrária no processo, a identidade root amplia o impacto potencial no host. Nenhum exploit, vetor remoto ou execução arbitrária foi observado. A configuração efetiva pode ser alterada por drop-in ou política externa, que não foram inspecionados.

Recomendação para A00: mapear capabilities e arquivos necessários para cada daemon e perfil de transporte; avaliar contas separadas, grupo fips, CapabilityBoundingSet, AmbientCapabilities e restrições de filesystem/system calls; então validar control socket, diretórios de estado, TUN, raw/Ethernet/BLE, nftables, proxy NDP e subprocessos ip em instalação descartável. Não fixar uma lista de capabilities antes dessa matriz.

## Limites e próximos passos

- Restrito às unidades systemd/Debian e documentação empacotada no commit fixado; não cobre init OpenWrt, NixOS, FreeBSD, containers, overrides locais ou configuração ativa de hosts.
- O daemon suporta perfis de transporte distintos. Os comentários de unidade não bastam para provar o conjunto mínimo de privilégios nem a viabilidade de todas as opções com usuário não-root.
- Nenhuma unidade, instalador, subprocesso, capability, daemon, build ou teste foi executado.
- P27 fez pré-revisão do instalador e suas ações privilegiadas; P137 aprofunda a identidade e os limites declarados pelas unidades do daemon/gateway.
- Matriz N/D, revisão humana, fallback de arquitetura e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [Unidade systemd fips: identidade e hardening](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/packaging/systemd/fips.service#L6-L34)
- [Unidade systemd fips-gateway: ExecStartPre e hardening](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/packaging/systemd/fips-gateway.service#L7-L37)
- [Cópia Debian de fips.service](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/packaging/debian/fips.service#L11-L38) e [cópia Debian do gateway](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/packaging/debian/fips-gateway.service#L7-L37)
- [Instalador cria o grupo fips, sem criar usuário de serviço](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/packaging/systemd/install.sh#L53-L58) e [configura o diretório runtime](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/packaging/systemd/install.sh#L152-L160)
- [Guia: grupo de controle, ativação opt-in do gateway e capabilities para BLE](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/packaging/systemd/README.install.md#L31-L35) e [alternativa para o usuário do serviço](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551609a5c399f8353/packaging/systemd/README.install.md#L87-L89)
- [Gateway relata necessidade de CAP_NET_ADMIN ao criar tabela NAT](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551609a5c399f8353/src/bin/fips-gateway.rs#L539-L544) e [prepara rede por meio de ip](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551609a5c399f8353/src/gateway/net.rs#L63-L182)
- [systemd.exec: User= padrão root para serviços de sistema e sem bounding set não há limite de capabilities por unit](https://www.freedesktop.org/software/systemd/man/latest/systemd.exec)
- [P27 — triagem parcial do instalador systemd](A00-P27-BUILD-INSTALL-SCRIPT-REVIEW-2026-12-11.md)
