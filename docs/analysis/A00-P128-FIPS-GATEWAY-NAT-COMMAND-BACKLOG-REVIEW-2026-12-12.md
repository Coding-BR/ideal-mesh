# A00 P128 — backlog de comandos do worker NAT no gateway FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** verificar se a fila entre o loop principal do gateway e o worker NAT limita o acúmulo de comandos quando rebuilds de nftables são mais lentos que a chegada de alterações.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; `NatDriver`, `NatManager`, producer de eventos do `fips-gateway`, pool/rate limit e testes-fonte. Leitura estática; nenhum daemon, Netlink, nftables, build, teste ou tráfego foi executado.

**Riscos do método:** tempo real de rebuild, taxa de eventos em deployment, tamanho de heap e backlog não foram medidos. Crescimento depende de produtor superar a capacidade do worker por tempo sustentado.

**Interfaces e impacto:** evento de mapping → loop principal → canal Crossbeam do `NatDriver` → `NatTable::apply`/rebuild Netlink; também ordem de `Stop` no shutdown. Sem mudança de protocolo, arquitetura ou fonte upstream.

**Aceite:** confirmar tipo/capacidade do canal, ritmo dos produtores, drenagem/batching do worker e cobertura dos testes; condicionar impacto a throughput medido ainda ausente.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Canal NAT | `NatDriver::start` cria `commands` com `crossbeam_channel::unbounded`; `submit` faz `send` síncrono sem retorno de `Full` nem backpressure por capacidade. | Não existe teto de quantidade de `NatCommand` nessa fila. |
| Producer | O loop principal consome `PoolEvent` e chama `nat_driver.submit(command)` antes de continuar. O canal `PoolEvent` de 64 itens de P125 não limita a fila downstream enquanto o loop continua drenando eventos. | Se o consumidor do canal principal acompanha o producer melhor que o worker NAT, comandos podem transferir-se para a fila unbounded. |
| Worker | Ao receber um comando, o worker coleta comandos pendentes com `try_iter()` para um `Vec`, chama `table.apply(&batch)` e só depois retorna a receber. A documentação do worker diz que um rebuild pode esperar segundos pelo kernel e agrupa o lote em uma reconstrução. | Enquanto `apply` aguarda, novos comandos podem se acumular. O batching reduz reconstruções, mas não impõe limite ao backlog ou ao tamanho do vetor drenado. |
| Admissão no pool | O pool limita mappings simultâneos a 1.000, com burst de 50 e depois taxa de 10 novos mappings/s. Mappings no teto podem ser evictados; uma alocação nova pode emitir remoção e criação. | Limite de mappings vivos e rate limit reduzem a entrada, mas não limitam o total histórico de comandos pendentes durante churn prolongado. A taxa pode superar o worker se os rebuilds forem mais lentos. |
| Shutdown | `Stop` usa o mesmo canal de comandos. O worker pode drenar alterações pendentes e aplicar o lote antes de chamar cleanup. `NAT_STOP_TIMEOUT` limita a espera do driver a 10 s (P127). | Um backlog pode atrasar a confirmação de Stop e contribuir para o caminho P127 de cleanup não confirmado; não foi medido nem reproduzido. |
| Testes-fonte | `queued_changes_are_applied_in_one_rebuild` bloqueia um fake, enfileira nove comandos adicionais e verifica batching. Não fixa teto, testa produtor contínuo acima do ritmo do worker nem verifica bytes/backlog em operação real. | Há cobertura de ordenação/batching pequeno, não de crescimento sustentado da fila. Nenhum teste foi executado. |

## Resultado e classificação

**Fila unbounded pode acumular alterações NAT sob backpressure do worker.** Se o `NatManager::apply` passar intervalos mais longos em rebuild do que o loop principal leva para submeter eventos, os `NatCommand` ficam na fila Crossbeam sem teto. Uma fonte de mappings pode continuar produzindo eventos ao longo do tempo; o teto de mappings simultâneos não é um limite para o histórico ainda não processado. O Stop também entra nessa fila e pode esperar atrás de mudanças acumuladas antes do cleanup.

O efeito potencial é crescimento de memória e atraso entre o estado desejado do pool/DNS e as regras NAT aplicadas; um backlog grande também pode aumentar o tempo de shutdown. O cenário exige throughput sustentado acima do worker e depende de frequência de mapping, evicções, tempo do kernel e comportamento da máquina. A taxa limite de pool é 10/s após burst de 50, e não foi demonstrado que o worker fique abaixo dessa taxa. Sem medida de crescimento, atraso de regra ou impacto em tráfego; não se atribui exploração remota.

Medir rebuild e backlog sob configuração representativa. Avaliar capacidade finita com política explícita de coalescência/rejeição; preservar ordem de remove/add por VIP e garantir que Stop não aguarde indefinidamente alterações antigas. Adicionar teste de carga com worker fake lento, produção contínua, limite de memória, recuperação e shutdown.

## Limites e próximos passos

- Restrito ao canal de comandos entre `fips-gateway` e seu worker NAT no SHA indicado.
- Sem build, testes, daemon, Netlink, alteração de firewall, tráfego ou medição de memória/latência.
- Medir razão producer/worker, tamanho da fila e latência de aplicação em laboratório descartável.
- P125 trata a fila PoolEvent limitada de 64; P127 trata confirmação de cleanup quando Stop excede 10 s. Este recorte cobre a fila downstream unbounded e como ela pode contribuir para P127.
- Matriz N/D, revisão humana, fallback e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [Canal unbounded e producer `submit`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L1182-L1230)
- [Worker drena comandos e aplica o lote](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L1280-L1312)
- [Loop principal consome eventos e submete NAT](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L743-L766)
- [Limite de mappings e rate limits](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/pool.rs#L17-L23)
- [Evicção e alocação de novo mapping](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/pool.rs#L1350-L1415)
- [DNS envia remoção/criação para o loop do gateway](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/dns.rs#L487-L504)
- [Teste de batching com nove comandos pendentes](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L3218-L3242)
- [Timeout do worker NAT e P127](A00-P127-FIPS-GATEWAY-NAT-CLEANUP-TIMEOUT-REVIEW-2026-12-12.md)
