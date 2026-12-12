# A00 P131 — shutdown do gateway aguarda a leitura conntrack do tick

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** verificar se o tick do gateway para prontamente quando o shutdown é sinalizado ou se operações já iniciadas atrasam a limpeza de rede/NAT.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; task periódica, leitor proc/Netlink e sequência de shutdown. Leitura estática; nenhum gateway, kernel, Netlink, build, teste, serviço ou tráfego foi executado.

**Riscos do método:** tempo de leitura e comportamento de parada do service manager não foram medidos. A análise identifica a ordem de awaits, não prova que a leitura exceda um prazo em deployment.

**Interfaces e impacto:** SIGTERM/SIGINT → watch de shutdown → tick do pool → gravação final de estado → cleanup proxy NDP e NAT. Sem mudança de protocolo, arquitetura ou fonte upstream.

**Aceite:** confirmar quando o tick observa o sinal, se o processo principal espera a task e se o leitor tem prazo total antes do cleanup.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Sinal do tick | O tick usa `tokio::select!` entre intervalo e `tick_shutdown.changed()`. Dentro do branch do intervalo, aguarda `read_conntrack`, pode aguardar `save_pool_state`, e então envia eventos. | Se o sinal chega enquanto um branch está executando, a task não verifica `changed()` até os awaits atuais retornarem e o controle voltar ao `select!`. |
| Leitor aguardado | `read_conntrack` aguarda uma closure `spawn_blocking`. No caminho proc, `read_to_string` lê o arquivo integral sem timeout local. No Netlink, cada recepção tem timeout de 2 s, mas o loop continua até `Done`, sem deadline para o dump completo. | A task pode aguardar além de um tick; não há limite total documentado nessa fronteira. Tabela grande pode aumentar o tempo, mas não foi medida. |
| Ordem no shutdown | Após sair do loop principal, o binário fecha `event_rx`, envia o watch de parada, aguarda tasks e faz `tick_task.await` sem timeout. Só depois grava o estado final e chama `net_setup.cleanup()` e `nat_driver.shutdown()`. | O timeout de 10 s do NAT começa apenas depois que o tick termina. Se a leitura/await atrasar além do limite de parada externo, o processo pode ser encerrado antes de iniciar os cleanups. |
| Escopo relacionado | P126 cobre o loop principal parado em `ip -6 neigh`; P127 cobre o resultado do cleanup NAT depois que `shutdown()` é chamado; P130 cobre o custo de leitura por tick. | Este recorte cobre a espera da task do tick durante shutdown, que precede e pode impedir ambos os cleanups. Nenhum desses limites prova atraso em runtime. |
| Cobertura | Foram revisados os caminhos de parada e de leitura. Não foi executado teste de sinal durante dump conntrack pendente nem de cleanup após timeout. | A sequência é confirmada estaticamente; atraso acima do prazo e estado residual não foram observados. |

## Resultado e classificação

**O shutdown do processo não cancela o branch atual do tick.** Se o signal chega durante a leitura, o branch ainda aguarda o snapshot e continua o trabalho do tick; depois a task volta ao `select!` e só então observa o watch. O código principal aguarda a task sem timeout antes de gravar estado final e limpar proxy NDP/NAT.

Uma leitura proc lenta ou dump Netlink extenso pode, condicionalmente, prolongar esse await. Se a duração superar o prazo do service manager descrito em P126, o gerenciador pode encerrar o processo antes de `net_setup.cleanup()` e `nat_driver.shutdown()` começarem. P127 limita apenas a espera de cleanup NAT já iniciado. Não se observou leitura lenta, encerramento forçado ou regra residual.

Avaliar uma fronteira de cancelamento/timeout para o trabalho do tick que permita avançar ao cleanup sem tratar leitura parcial como snapshot vazio; definir como lidar com a closure blocking já iniciada. Cobrir com leitor fake bloqueável, sinal de shutdown, deadline e verificação de que a limpeza NAT/rede é alcançada.

## Limites e próximos passos

- Restrito à task de tick do gateway Linux no SHA fixado; não analisa todos os caminhos de shutdown do daemon FIPS.
- Sem build, teste, daemon, Netlink, mudança de firewall, serviço ou tráfego.
- Não foi demonstrado que o leitor excede os prazos de systemd/OpenWrt nem que cleanup deixa estado residual.
- P126 trata subprocesso `ip` no loop principal; P127 trata resultado da confirmação NAT; P130 trata custo da coleta. Este relatório rastreia a espera do tick até a ordem dos cleanups.
- Matriz N/D, revisão humana, fallback de arquitetura e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [Branch do tick e awaits de leitura/escrita](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L662-L723)
- [Shutdown aguarda tick antes do estado final e cleanup](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L800-L847)
- [Leitura conntrack em `spawn_blocking`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L72-L87)
- [Leitura integral do arquivo proc](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/pool.rs#L248-L257)
- [Timeout por recepção e dump Netlink até `Done`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/conntrack.rs#L25-L65)
- [P126: prazos de parada do pacote e operação `ip`](A00-P126-FIPS-GATEWAY-SHUTDOWN-DURING-IP-COMMAND-REVIEW-2026-12-12.md)
- [P127: prazo do cleanup NAT](A00-P127-FIPS-GATEWAY-NAT-CLEANUP-TIMEOUT-REVIEW-2026-12-12.md)
- [P130: custo da tabela lida por tick](A00-P130-FIPS-GATEWAY-CONNTRACK-SNAPSHOT-COST-REVIEW-2026-12-12.md)
