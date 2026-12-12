# A00 P123 — retry de inclusão proxy NDP no gateway FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** acompanhar uma falha ao adicionar a entrada proxy NDP de um mapping DNS e verificar se o gateway tenta novamente enquanto o mapping continua ativo.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; `src/gateway/dns.rs`, `src/bin/fips-gateway.rs`, `src/gateway/net.rs`, `src/gateway/nat.rs` e testes/fontes de integração relacionados. Leitura estática; nenhum comando `ip`, estado de vizinhos, build ou tráfego foi executado.

**Riscos do método:** não foi induzida falha de `ip neigh add` nem verificada a conectividade de cliente. O efeito depende de uma falha local da operação e de a topologia exigir proxy NDP para alcançar o endereço virtual.

**Interfaces e impacto:** resposta DNS AAAA, evento `MappingCreated`, worker NAT, comando `ip -6 neigh add proxy`, latch de log NDP e acesso LAN aos VIPs. Sem mudança de protocolo, arquitetura ou fonte upstream.

**Aceite:** rastrear a criação até a resposta DNS, o resultado do comando NDP, o tratamento de novas consultas e qualquer retry; distinguir indisponibilidade de acesso não autorizado.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Alocação e resposta DNS | `resolve_query` cria ou reutiliza o mapping. Apenas quando `allocation.is_new` envia `MappingCreated`; depois constrói resposta AAAA. `serve` envia essa resposta sem receber confirmação de NAT ou NDP. | O cliente pode receber o VIP sem confirmação de que a entrada proxy NDP foi instalada. A fila aguarda espaço para enfileirar o evento, não o resultado dos módulos de rede. |
| Execução do evento | O loop principal recebe `MappingCreated`, enfileira `NatCommand::Add` via `NatDriver::submit` e chama `add_proxy_ndp`. `submit` só confirma o envio ao canal NAT; a aplicação do rebuild ocorre no worker separado. | A resposta DNS não é condicionada ao resultado da criação da entrada proxy NDP. |
| Falha de inclusão | Em status não zero diferente de “File exists”, `add_proxy_ndp` retorna erro antes de incluir o VIP em `proxy_entries`. O chamador passa o erro a `report_proxy_ndp`, que apenas registra no nível de log escolhido pelo latch. Não agenda retry, tarefa ou evento. Erro ao iniciar `ip` também retorna sem agendamento. | Uma falha não cria um mecanismo de nova tentativa para a entrada. O tracking para cleanup representa apenas inclusões que retornaram sucesso. |
| Consulta subsequente | `allocate_at` retorna mapping já existente com `is_new = false`. `resolve_query` só emite `MappingCreated` quando `is_new` é verdadeiro. Assim, repetir a consulta enquanto o mapping existir não chama `add_proxy_ndp` novamente. | Um erro transitório de inclusão não é recuperado por uma reconsulta DNS comum; é preciso um novo ciclo que produza mapping novo ou uma ação externa. |
| Retry NAT separado | `NatManager` mantém `rebuild_pending` após erro de rebuild. `NatDriver` tenta o estado desejado a cada `RETRY_INTERVAL` de 10 s e publica recuperação. O worker NAT não reaplica proxy NDP. | O mecanismo de retry NAT não cobre a operação separada de vizinhança. Um retry do rebuild não restaura sozinho a entrada NDP ausente. |
| Topologia e consequência | O gateway usa entradas proxy NDP para VIPs na interface LAN. `ip-neighbour(8)` documenta `proxy` como indicação de que o host atua em proxy para aquele vizinho; a documentação de troubleshooting do FIPS instrui verificar a entrada e diz que sua ausência impede o gateway de responder à solicitação de vizinho. | Em clientes/topologias dependentes desse proxy, o VIP anunciado por DNS pode não ser alcançável. Uma rota explícita via gateway pode não depender da mesma resposta NDP. Nenhuma topologia foi exercitada. |
| Testes-fonte | O teste unitário de `net.rs` verifica o latch de logs `NdpLog`. O script `testing/static/scripts/gateway-test.sh` conta falhas NDP numa execução normal e espera zero; não injeta erro de inclusão nem verifica retry após recuperação. | Não localizei cobertura de falha transitória seguida de recuperação. Nenhum teste foi executado. |

## Resultado e classificação

**Falha de inclusão proxy NDP sem retry por mapping.** Para uma criação nova, o evento é consumido uma vez. Se `ip -6 neigh add proxy` retornar erro, o gateway registra o resultado, mas não mantém a operação pendente. Reconsultar o mesmo nome reutiliza o mapping existente e não reemite `MappingCreated`; logo, não repete a inclusão. Como DNS não espera confirmação de NDP, o cliente pode ter recebido o VIP mesmo quando a inclusão falha.

O impacto estático é disponibilidade: clientes que dependem do proxy NDP podem não alcançar aquele VIP até que outro ciclo crie um mapping novo ou que a entrada seja corrigida externamente. O alcance depende do L2/roteamento e da falha local. Não foi demonstrada exploração remota, acesso indevido ou falha real de rede. P121 trata separadamente o cleanup de remoção; este relatório cobre apenas inclusão e retry.

Para corrigir, manter inclusão pendente por VIP e reconciliar falhas com retry limitado/backoff e logs agregados, ou reconciliar periodicamente os mappings ativos com as entradas esperadas. Preservar a política de ownership para entradas preexistentes (“File exists”). Cobrir falha de add, reconsulta do mapping, recuperação e ausência de duplicação/remoção indevida com executor de comando substituível.

## Limites e próximos passos

- Restrito à inclusão proxy NDP no gateway Linux e ao FIPS SHA indicado; regras/firewall e topologias de implantação não foram verificadas em runtime.
- Sem build, testes, comando `ip`, estado de vizinhos ou tráfego.
- Confirmar contrato operacional esperado para retry/reconciliação e acrescentar cobertura de falha transitória.
- Matriz N/D, revisão humana, fallback e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [DNS aloca, emite evento apenas para mapping novo e constrói a resposta](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/dns.rs#L469-L517)
- [Servidor envia resposta depois de `respond`, sem confirmação dos módulos de rede](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/dns.rs#L231-L269)
- [Execução e logging do `MappingCreated`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L743-L766)
- [Inclusão proxy NDP e tracking em sucesso](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/net.rs#L95-L125)
- [Latch de log e teste-fonte](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/net.rs#L197-L289)
- [Retry periódico do worker NAT](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L1277-L1316)
- [Teste de limites em execução normal](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/testing/static/scripts/gateway-test.sh#L2727-L2792)
- [Troubleshooting FIPS: entrada proxy ausente](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/docs/how-to/troubleshoot-gateway.md#L341-L355)
- [Linux man-pages: `ip neigh` e a opção proxy](https://man7.org/linux/man-pages/man8/ip-neighbour.8.html)
- [P121 — cleanup de remoção proxy NDP](A00-P121-FIPS-LINUX-GATEWAY-PROXY-NDP-CLEANUP-REVIEW-2026-12-12.md)
