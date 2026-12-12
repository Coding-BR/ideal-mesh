# A00 P124 — serialização de consultas DNS no gateway FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** verificar se uma consulta `.fips` lenta no upstream impede o atendimento das consultas seguintes no listener DNS do gateway.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; `src/gateway/dns.rs`, limite de alocação em `src/gateway/pool.rs`, testes de DNS e teste de integração do gateway. Leitura estática; nenhum daemon, listener, build ou tráfego foi executado.

**Riscos do método:** a duração efetiva do daemon e a fila UDP do kernel não foram medidas. O atraso depende de respostas upstream lentas ou ausentes; não se atribui origem remota ao problema do upstream.

**Interfaces e impacto:** listener UDP configurado, daemon FIPS upstream, loop de `dns::serve`, `UPSTREAM_TIMEOUT` e limites de criação de mappings do pool. Sem mudança de protocolo, arquitetura ou fonte upstream.

**Aceite:** rastrear o ciclo de uma datagrama até `recv_from` seguinte, identificar o timeout e a posição do rate limit, e condicionar a consequência à acessibilidade do listener.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Loop do listener | `serve` tem um único loop: recebe uma datagrama, chama `respond(...).await`, envia a resposta e só então volta a `recv_from`. O caminho não cria uma task por consulta nem usa um limite de concorrência. | Enquanto uma chamada a `respond` espera, a task DNS não inicia o tratamento das datagramas seguintes. Isso serializa o trabalho desse listener, sem bloquear as demais tasks async do runtime. |
| Tempo upstream | Uma consulta `.fips` cria socket UDP, conecta ao upstream, envia uma query e espera resposta correspondente até `UPSTREAM_TIMEOUT`, cinco segundos. Se nenhuma resposta correspondente chega, retorna `SERVFAIL` ao fim do prazo; erros de socket podem retornar antes. | Uma consulta pode reter o único handler DNS por até cinco segundos na etapa de resposta. Datagrama não correspondente também é descartada sob o mesmo deadline. |
| Rate limit | `resolve_query` consulta o upstream antes de verificar o tipo de consulta e antes de chamar `pool.allocate`. `MAPPING_BURST`/`MAPPING_RATE` são aplicados no pool somente depois da resposta AAAA e não existem como admission control anterior ao encaminhamento DNS. Consultas de aliases existentes ou tipos que retornam NODATA ainda passam pelo upstream. | O limite de novas alocações não limita a quantidade de round trips upstream por clientes do listener. |
| Alcance | O padrão documentado escuta em `[::1]:5365`; a implantação suportada encaminha consultas LAN via `dnsmasq`, e a configuração permite outro endereço de escuta. | A contenção só afeta clientes que conseguem consultar o listener ou seu encaminhador. O default loopback sozinho não expõe o socket diretamente à LAN. |
| Consequência | Se respostas upstream demorarem ou forem descartadas, cada consulta que chega à vez pode ocupar o handler até o deadline, atrasando as próximas e potencialmente fazendo clientes excederem seus próprios timeouts. Repetir queries lentas enquanto o listener está alcançável pode manter a fila atrasada. | É um risco condicional de disponibilidade/latência do serviço DNS; não demonstra bloqueio do restante do gateway, acesso não autorizado ou origem remota do atraso. |
| Testes-fonte | Os testes de `dns.rs` cobrem respostas upstream simuladas e o loop de recepção com queries não `.fips`; não medem uma query `.fips` bloqueada por resposta upstream lenta. `testing/static/scripts/gateway-test.sh` envia uma query e verifica `SERVFAIL` após parar o daemon, com espera de até oito segundos. | A cobertura consultada verifica uma falha upstream isolada, não a latência de outras queries durante atraso. Nenhum teste foi executado. |

## Resultado e classificação

**Head-of-line blocking condicional no listener DNS.** Uma consulta `.fips` aguarda o upstream dentro da única task que lê o socket; o prazo de recepção é cinco segundos. Até `respond` retornar, essa task não lê a próxima datagrama. O pool limita novas alocações somente depois do upstream, portanto não protege essa etapa contra muitas consultas que não geram mapping.

O efeito é atraso ou timeout para consultas DNS subsequentes quando o upstream responde lentamente, ou fica silencioso. O cenário é local à disponibilidade do listener: o default é loopback, embora o deployment suportado encaminhe consultas LAN a ele. Não foi observado tráfego, fila cheia, perda de datagrama ou indisponibilidade; não foi demonstrada exploração remota. Esse recorte não afeta diretamente as outras tasks do runtime Tokio.

Para reduzir contenção, considerar admission control antes do upstream e processamento concorrente com limite explícito, sem criar tasks ilimitadas. Manter timeout por request e garantir que a ordem dos eventos de mapping continue correta. Incluir um teste de integração com uma resposta upstream deliberadamente atrasada e dois clientes, verificando a política escolhida e o limite de recursos.

## Limites e próximos passos

- Restrito ao listener DNS UDP do gateway e ao FIPS SHA indicado; `dnsmasq`, filtros de rede e configurações de deployment efetivas não foram verificados.
- Sem build, testes, listener, daemon, tráfego ou medição de latência.
- Confirmar a latência real do upstream e testar atraso concorrente em laboratório descartável; avaliar limite global e por origem antes de encaminhar.
- Matriz N/D, revisão humana, fallback e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [Loop serial `serve` e envio antes do próximo receive](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/dns.rs#L231-L275)
- [Timeout e espera de resposta upstream](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/dns.rs#L25-L26)
- [Encaminhamento DNS antes do rate limit do pool](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/dns.rs#L318-L405)
- [Rate limit consultado na alocação posterior](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/pool.rs#L1364-L1385)
- [Configuração/deployment e timeout de 5 s no design](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/docs/design/fips-gateway.md#L244-L272)
- [Teste de integração de um `SERVFAIL` com daemon parado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/testing/static/scripts/gateway-test.sh#L2170-L2190)
- [Testes do loop DNS](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/dns.rs#L1600-L1690)
