# A00 P133 — cleanup de rede serial pode atrasar a remoção NAT no gateway FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** seguir a fase de cleanup depois que o gateway já entrou no shutdown, confirmar estaticamente sua ordem e verificar se a remoção proxy NDP/rota tem deadline antes do cleanup NAT.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; `NetSetup::cleanup`, comandos `ip`, ordem do shutdown e limites declarados pelos pacotes. Leitura estática; nenhum gateway, subprocesso, serviço, kernel, build, teste ou tráfego foi executado.

**Riscos do método:** nenhuma duração de comando foi medida e nenhum encerramento forçado ou estado residual de kernel foi observado. O efeito depende do tempo agregado de cleanup e do prazo externo restante.

**Interfaces e impacto:** SIGTERM/SIGINT → espera por tasks → remoções proxy NDP → remoção da rota local → `NatDriver::shutdown` → tabela nftables. Sem mudança de protocolo, arquitetura ou fonte upstream.

**Aceite:** confirmar a execução serial, a presença ou ausência de deadlines locais e globais, o ponto em que começa a espera limitada do NAT e limitar qualquer efeito ao que as fontes permitem concluir.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Remoção das entradas | `NetSetup::cleanup` copia `proxy_entries` e percorre cada endereço em um `for`; para cada um aguarda `remove_proxy_ndp`. Essa função chama `ip -6 neigh del proxy` e aguarda `Command::output()` sem timeout local. | O trabalho é serial e o código não define prazo por subprocesso. Se um comando não retornar, os próximos endereços e a rota não são alcançados. |
| Erros de remoção | `cleanup` acumula falhas e só emite o warning depois de percorrer a lista; uma falha retornada não interrompe a iteração. O pool declara teto de 1000 mappings vivos e seu comentário inclui o trabalho de shutdown nesse limite; isso não dá duração máxima a cada subprocesso nem ao cleanup total. | Em comandos que retornam, o cleanup continua; o tempo total pode crescer com a quantidade e a duração individual. Nenhuma latência foi medida. P121 cobre separadamente perda de tracking após erro. |
| Rota e NAT | A remoção da rota local é aguardada depois de todas as tentativas proxy NDP. O binário só chama `nat_driver.shutdown(NAT_STOP_TIMEOUT)` depois que `net_setup.cleanup().await` retorna. | O limite de 10 s do worker NAT não cobre a etapa serial anterior de rede; enquanto ela não retorna, o pedido de Stop NAT ainda não foi enviado. P127 cobre a confirmação depois que o método NAT começa. |
| Prazos externos | As unidades systemd declaram `TimeoutStopSec=15`; o script OpenWrt agenda SIGKILL após 3 s. | Se o cleanup ocupar o prazo restante desde a solicitação de parada, o supervisor pode terminar o gateway antes de remover a rota ou iniciar o cleanup NAT. Não foi observado que isso aconteça. |
| Cobertura e distinção | P126 acompanha um `ip` aguardado no loop principal; P131 acompanha o tick aguardado antes do cleanup; P132 cobre leituras durante startup; P133 começa depois que o shutdown normal já alcançou `NetSetup::cleanup`. | Este relatório cobre o custo agregado da fase de cleanup serial, ainda anterior ao pedido de Stop NAT. Nenhuma conclusão depende de os cenários dos relatórios anteriores ocorrerem. |

## Resultado e classificação

**O cleanup de rede não tem deadline total antes da remoção NAT.** No shutdown, o gateway aguarda serialmente um subprocesso `ip` por entrada proxy NDP, depois aguarda a tentativa de remover a rota local. Somente ao retornar dessa etapa ele envia Stop ao worker NAT e inicia a espera limitada de 10 s descrita em P127. O teto de 1000 mappings vivos limita o domínio do pool, mas não limita o tempo de cada subprocesso nem o tempo total de cleanup.

Se a sequência exceder o prazo externo restante, systemd ou OpenWrt pode terminar o gateway antes de iniciar a remoção da tabela nftables. Um comando que não retorna também impede a sequência de alcançar a rota e o NAT. Estado residual é uma possibilidade condicional; não se observou comando lento, kill forçado, rota persistente ou tabela NAT remanescente. Não se conclui impacto remoto.

Definir um deadline global de shutdown que considere a quantidade de entradas, o tempo dos subprocessos e os prazos empacotados; escolher explicitamente como limitar ou ordenar as tentativas quando o orçamento estiver acabando; refletir cleanup incompleto no resultado do processo. Cobrir com executor fake para comandos lentos, falhos e bloqueados e verificar que a política alcança o cleanup NAT dentro do orçamento pretendido.

## Limites e próximos passos

- Restrito à sequência final do gateway Linux no SHA fixado; não avalia todos os serviços que executam comandos `ip`.
- Sem build, testes, serviço, kernel, Netlink, firewall ou tráfego.
- O código não define deadline local nesses awaits; duração de processo e efeito do supervisor sobre subprocessos não foram medidos.
- P121 cobre tracking após falha proxy NDP; P122 cobre tracking da rota após erro; P126 e P131 cobrem waits anteriores ao cleanup; P127 cobre confirmação NAT; P132 cobre startup antes do loop de sinais.
- Matriz N/D, revisão humana, fallback de arquitetura e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [Iteração serial e rota após as entradas proxy NDP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/net.rs#L158-L194)
- [Cada remoção aguarda `ip -6 neigh del proxy`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/net.rs#L127-L154)
- [Shutdown do gateway chama cleanup de rede antes de NAT](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L838-L842)
- [Teto de mappings e comentário sobre trabalho de shutdown](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/pool.rs#L13-L17)
- [Timeout declarado de 10 s do worker NAT](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L86-L86)
- [Espera do shutdown do driver NAT](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L1244-L1262)
- [Timeout de parada systemd](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/packaging/systemd/fips-gateway.service#L28-L33)
- [Timeout de parada OpenWrt](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/packaging/openwrt-ipk/files/etc/init.d/fips-gateway#L30-L38)
- [P121 — tracking de proxy NDP](A00-P121-FIPS-LINUX-GATEWAY-PROXY-NDP-CLEANUP-REVIEW-2026-12-12.md); [P122 — tracking da rota](A00-P122-FIPS-LINUX-GATEWAY-LOCAL-ROUTE-CLEANUP-REVIEW-2026-12-12.md)
- [P126 — espera no loop por `ip`](A00-P126-FIPS-GATEWAY-SHUTDOWN-DURING-IP-COMMAND-REVIEW-2026-12-12.md); [P127 — confirmação do cleanup NAT](A00-P127-FIPS-GATEWAY-NAT-CLEANUP-TIMEOUT-REVIEW-2026-12-12.md); [P131 — espera do tick](A00-P131-FIPS-GATEWAY-SHUTDOWN-WAITS-FOR-CONNTRACK-REVIEW-2026-12-12.md); [P132 — sinal durante startup](A00-P132-FIPS-GATEWAY-STARTUP-CONNTRACK-SIGNAL-REVIEW-2026-12-12.md)
