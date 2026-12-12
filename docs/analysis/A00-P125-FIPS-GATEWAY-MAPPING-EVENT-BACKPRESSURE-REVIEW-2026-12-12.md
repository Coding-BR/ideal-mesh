# A00 P125 — backpressure de eventos de mapping no gateway FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** verificar se a entrega de eventos de mapping ao gateway NAT pode manter uma consulta DNS pendente depois da resposta do upstream.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; `src/gateway/dns.rs`, `src/bin/fips-gateway.rs`, `src/gateway/net.rs`, limites do pool e testes-fonte relacionados. Leitura estática; nenhum comando `ip`, daemon, listener, build ou tráfego foi executado.

**Riscos do método:** não foram medidos tempos de subprocessos, ritmo de consumo do canal, frequência de evicções nem comportamento do host. A contenção descrita depende de a fila encher; não se afirma que isso ocorra em operação normal.

**Interfaces e impacto:** listener DNS, `PoolEvent`, canal Tokio limitado, consumidor de eventos do gateway, worker NAT e subprocessos Linux `ip -6 neigh`. Sem mudança de protocolo, arquitetura ou fonte upstream.

**Aceite:** rastrear mutação do pool → envio do evento → consumo e operação de rede → resposta DNS; identificar capacidade/espera do canal e limitar a consequência ao cenário de backpressure.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Produção DNS | Depois de `pool.allocate`, `resolve_query` envia `MappingRemoved` se houve evicção e `MappingCreated` para mapping novo, ambos por `event_tx.send(...).await`. Só então constrói a resposta AAAA. | A resposta DNS espera a aceitação dos eventos; não há timeout local nesse envio. |
| Canal | `fips-gateway` cria `mpsc::channel::<PoolEvent>(64)`. O sender é clonado para `dns::serve`; outro sender é movido ao tick do pool, que também envia eventos com `.await`. | A fila é limitada e tem mais de um produtor. Um consumidor atrasado pode fazer os produtores aguardarem espaço. |
| Consumidor | O loop principal recebe um evento, submete a operação NAT e, antes de voltar ao `select!`, aguarda `net_setup.add_proxy_ndp` ou `remove_proxy_ndp`. | A leitura do próximo evento depende do término da operação corrente; não há worker separado para esse processamento no caminho examinado. |
| Operação de rede | As funções de proxy NDP iniciam `ip -6 neigh add/del proxy` e aguardam `.output().await`; o recorte não aplica timeout ao subprocesso. | Uma operação lenta ou que não termine pode prolongar a pausa do consumidor. Não foi observado subprocesso travado. |
| Produção possível | O pool tem burst 50 e taxa 10 mappings/s. Uma alocação no teto pode evictar um mapping antigo; `resolve_query` então envia remoção e criação. O tick também pode emitir remoções. | O rate limit de alocação não prova que a fila sempre permaneça abaixo de 64 eventos, especialmente quando há evicções e o consumidor está lento. |
| Testes-fonte | Testes de `dns.rs` criam canais pequenos e verificam eventos com `try_recv`; os recortes lidos não bloqueiam o consumidor, enchem a fila nem atrasam um subprocesso `ip`. | Não há cobertura consultada para a propagação de backpressure até o listener DNS. Nenhum teste foi executado. |

## Resultado e classificação

**Espera condicional no envio de eventos de mapping.** Se o consumidor de eventos ficar lento o bastante para ocupar os 64 lugares do canal, o próximo `send().await` do handler DNS não conclui. Como `serve` também atende datagramas em série, a resposta atual e o receive seguinte ficam pendentes até que o consumidor libere espaço. O prazo de cinco segundos do upstream cobre apenas a recepção da resposta upstream; não limita a espera posterior pelo canal.

O consumidor realiza operações de proxy NDP em série e espera o subprocesso `ip` terminar. O efeito depende de fila cheia e atraso local do consumidor/subprocesso, ou de backlog de eventos de tick. Clientes só chegam a esse caminho se puderem consultar o listener e obtiverem um novo mapping; rate limits reduzem a produção, mas não são uma garantia de capacidade do canal. Não foi demonstrada origem remota do atraso, fila cheia, travamento de `ip` ou indisponibilidade. O `await` permite que outras tasks Tokio sejam escalonadas; não é bloqueio síncrono do runtime inteiro.

Avaliar timeout e supervisão para operações `ip`, além de uma política explícita para canal cheio. Qualquer desacoplamento precisa preservar a ordem `MappingRemoved` → `MappingCreated` e os requisitos de NAT/NDP antes de alterar a semântica da resposta. Adicionar teste com consumidor deliberadamente parado/lento, fila saturada, evento de evicção e encerramento controlado.

## Limites e próximos passos

- Restrito à fila de eventos do gateway Linux no SHA FIPS indicado; subprocessos e comportamento de kernel não foram executados.
- Sem build, testes, listener, daemon, comando de rede ou medição de latência.
- Medir tempo de aplicação de proxy NDP e documentar a política ao saturar o canal em laboratório descartável.
- Matriz N/D, revisão humana, fallback e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [Envio DNS assíncrono de remoção/criação antes de responder](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/dns.rs#L487-L504)
- [Canal de 64 e produtores DNS/tick](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L601-L608)
- [Tick envia eventos por await](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L711-L719)
- [Consumidor serial e espera das operações proxy NDP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L743-L766)
- [Subprocessos `ip` sem timeout local](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/net.rs#L96-L152)
- [Burst e taxa de novas alocações](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/pool.rs#L20-L23)
- [Testes de emissão de eventos DNS](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/dns.rs#L648-L672)
