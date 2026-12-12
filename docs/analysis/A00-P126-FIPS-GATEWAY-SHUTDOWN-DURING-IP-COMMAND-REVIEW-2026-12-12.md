# A00 P126 — supervisão e shutdown durante comando `ip` no gateway FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** verificar se uma operação de proxy NDP que demora a terminar atrasa a reação do processo do gateway a sinais de parada e a falhas supervisionadas.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; loop principal de `src/bin/fips-gateway.rs`, `src/gateway/net.rs`, unidades systemd, init OpenWrt e testes-fonte de parada. Leitura estática; nenhum sinal, daemon, listener, build, subprocesso ou tráfego foi executado.

**Riscos do método:** duração e resposta dos comandos `ip` a sinais não foram medidas. A parada incompleta depende do comando não retornar dentro do prazo externo; o recorte não demonstra que isso ocorre em operação.

**Interfaces e impacto:** sinais SIGTERM/SIGINT, supervisão do worker NAT e da task DNS, subprocessos Tokio `ip`, limpeza de NDP/nftables e prazos dos pacotes de serviço. Sem mudança de protocolo, arquitetura ou fonte upstream.

**Aceite:** seguir o loop de eventos até a espera do subprocesso e o caminho de cleanup; identificar os limites externos documentados e o que os testes de parada cobrem.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Loop principal | O processo roda com Tokio `current_thread`. O `select!` trata `SIGTERM`, `SIGINT`, término do worker NAT e encerramento inesperado da task DNS. No ramo de evento, envia comando NAT e depois aguarda `add_proxy_ndp`/`remove_proxy_ndp` antes de voltar ao `select!`. | Enquanto esse ramo aguarda, o loop principal não seleciona os demais ramos; eles só podem ser observados quando o comando retorna. Tasks separadas do runtime continuam podendo executar. |
| Subprocesso | `NetSetup` executa `ip -6 neigh add/del proxy` via `tokio::process::Command::output().await`; o caminho não aplica timeout de aplicação. | Um comando lento pode atrasar o loop principal; não foi observado comando travado. |
| Shutdown limpo | Só depois de sair do loop o programa fecha o canal, sinaliza as tasks, aguarda DNS/tick, grava estado e executa `net_setup.cleanup()` e `nat_driver.shutdown(...)`. | Se a espera do subprocesso ultrapassar o prazo de parada externo, o código de cleanup pode não ser alcançado antes do encerramento forçado. O estado residual não foi verificado. |
| Prazos declarados | As unidades systemd fixam `TimeoutStopSec=15`. O init OpenWrt define `GW_KILL_AFTER=3` e envia SIGKILL ao processo gateway se ainda estiver ativo após SIGTERM. | Há prazo finito de parada nesses empacotamentos; não foi medido se `ip` retorna antes dele nem como cada host encerra os descendentes. |
| Testes-fonte | `gateway-test.sh` chama `docker stop --time=10` após as fases e verifica mensagem de shutdown limpo. `startup-stop-test.sh` cobre sinais durante inicialização do daemon FIPS, não enquanto `fips-gateway` espera `ip`. | Os recortes consultados cobrem parada sem operação `ip` deliberadamente atrasada, não reação a sinal sob esse bloqueio. Nenhum teste foi executado. |

## Resultado e classificação

**Atraso condicional de supervisão e shutdown.** Se SIGTERM/SIGINT, término do NAT worker ou falha da task DNS ocorrer durante a espera pelo subprocesso, o loop principal não volta ao `select!` até a chamada `output().await` concluir. Se a espera superar o limite de parada do pacote, o gerenciador pode encerrar o processo antes da rotina que remove proxy NDP e limpa a tabela NAT.

O efeito depende de uma operação local `ip` durar mais que o esperado, seguida de sinal/falha no intervalo e prazo externo insuficiente. Não foi demonstrado travamento, encerramento forçado, regra residual ou interrupção remota. A tarefa DNS e o tick pool continuam separados e podem ser escalonados; a constatação se limita à supervisão/limpeza pelo loop principal. P125 cobre a espera DNS quando o canal de eventos enche, mecanismo relacionado mas distinto.

Avaliar timeout/cancelamento da operação `ip` e uma forma de manter supervisão e shutdown responsivos durante esse trabalho. A mudança deve preservar a ordem de eventos e a limpeza de recursos. Incluir teste com executor substituível que permaneça pendente, sinal de parada, limite configurado e verificação de cleanup.

## Limites e próximos passos

- Restrito à operação de proxy NDP e ao fluxo de parada do gateway Linux no SHA indicado.
- Sem build, teste, sinal, comando `ip`, daemon, tráfego ou medição.
- Confirmar comportamento de encerramento dos subprocessos e cleanup em laboratório descartável para systemd e OpenWrt.
- Matriz N/D, revisão humana, fallback e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [Runtime e registro de sinais](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L221-L227)
- [Select do loop e espera proxy NDP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L735-L799)
- [Cleanup após a saída do loop](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L800-L840)
- [Subprocessos proxy NDP sem timeout local](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/net.rs#L96-L152)
- [Prazo systemd](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/packaging/systemd/fips-gateway.service#L25-L31)
- [Prazo de parada no init OpenWrt](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/packaging/openwrt-ipk/files/etc/init.d/fips-gateway#L32-L36)
- [Teste de shutdown normal do gateway](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/testing/static/scripts/gateway-test.sh#L2192-L2202)
