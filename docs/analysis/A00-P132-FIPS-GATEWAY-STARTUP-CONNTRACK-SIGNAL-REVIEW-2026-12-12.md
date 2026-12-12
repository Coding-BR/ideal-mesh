# A00 P132 — startup do gateway não trata sinal durante leituras conntrack

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** verificar se o gateway interrompe o startup com limpeza quando SIGTERM/SIGINT ocorre após efeitos de rede serem instalados, mas antes do loop principal.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; registro/seleção de sinais, criação da tabela NAT, rota do pool e leituras conntrack iniciais. Leitura estática; nenhum gateway, serviço, kernel, Netlink, build, teste ou tráfego foi executado.

**Riscos do método:** duração das leituras, comportamento do service manager e estado residual de kernel não foram medidos. A análise condiciona o efeito à janela entre SIGTERM e término forçado do processo.

**Interfaces e impacto:** startup → tabela nftables → rota local do pool → sondagem/leitura conntrack → entrada no loop de sinais → limpeza. Sem mudança de protocolo, arquitetura ou fonte upstream.

**Aceite:** confirmar ordem de instalação, número de leituras antes da seleção de sinal, limites temporais das leituras e prazos dos pacotes que podem encerrar o processo.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Seleção de sinal | SIGTERM/SIGINT são registrados na entrada de `main`. Antes dos recursos, a sondagem DNS usa `select!` e sai no sinal. Depois dela, a próxima seleção dos sinais fica no loop principal, criado após inicialização do pool, NAT, rota, sondagens, gravação de estado e tasks. | Um sinal recebido nessa fase pode ficar pendente enquanto o startup continua; não há seleção do sinal entre as leituras conntrack. |
| Efeitos já instalados | `NatManager::new` faz rebuild/cria a tabela; `set_port_forwards` aplica as regras configuradas; `net_setup.add_pool_route()` roda antes da sondagem e marca `route_added` quando adiciona uma rota nova. | Se o processo for terminado à força nessa janela, a tabela NAT e uma rota recém-adicionada podem permanecer sem cleanup. Se o prefixo já existia, o código aceita “File exists” e não assume ownership; P122 cobre esse caso separado. Estado residual não foi observado. |
| Leituras de startup | `report_conntrack_source()` executa `probe_conntrack` em `spawn_blocking`. Se obtiver uma fonte, o código faz ainda `MAX_ABSENT_READS` leituras completas em série, hoje três, com `read_conntrack().await` em cada uma. Só depois grava o estado inicial, inicia tasks e chega ao loop que trata sinais. | Com fonte legível, são até quatro snapshots completos antes de processar o sinal. Não há limite total de tempo nessas chamadas; P130 analisa o custo por tabela. |
| Prazo externo | O pacote systemd declara `TimeoutStopSec=15`; o init OpenWrt envia SIGTERM e agenda SIGKILL após `GW_KILL_AFTER=3`. | Se a janela de startup após o sinal exceder o prazo configurado, o gerenciador pode encerrar o processo antes da limpeza. Os arquivos fixam prazos; não medem o caso de leitura lenta. |
| Limpeza normal | O caminho normal só chega a `net_setup.cleanup()` e `nat_driver.shutdown()` depois que o loop principal recebe o sinal e quebra. | Sinal pendente preserva cleanup apenas se o startup chegar ao loop antes de o prazo externo expirar. |

## Resultado e classificação

**Leituras conntrack de inicialização ficam entre instalação de recursos privilegiados e tratamento do sinal.** O gateway cria a tabela NAT e tenta adicionar a rota local; em seguida faz uma sondagem completa e, quando a fonte responde, três snapshots completos adicionais. Essas awaits não estão dentro de um `select!` que observe SIGTERM/SIGINT. O código grava o estado inicial e cria tasks antes de entrar no loop de sinais.

Se uma parada ocorrer durante essas leituras e elas, junto com o restante do startup, demorarem mais que o prazo de systemd/OpenWrt, o gerenciador pode enviar SIGKILL antes do cleanup normal. Isso pode deixar a tabela NAT e uma rota que o processo adicionou presentes. O efeito exige leitura lenta e parada coincidente; não se observou atraso, kill forçado nem estado residual. A sondagem DNS anterior tem tratamento específico de sinal e ocorre antes dos recursos; não cobre esta janela posterior.

Avaliar um supervisor de startup que trate sinal após cada efeito privilegiado, interrompa ou limite as sondagens e execute cleanup antes de sair. Definir a política para uma operação `spawn_blocking` já iniciada. Cobrir com leitor fake bloqueável: parar após criação NAT/rota, verificar limpeza e respeitar os prazos dos dois pacotes.

## Limites e próximos passos

- Restrito ao startup do gateway Linux no SHA fixado; não avalia todos os caminhos de parada do daemon FIPS.
- Sem build, teste, serviço, kernel, Netlink, alteração de firewall ou tráfego.
- O número e ordem de leituras são estáticos; duração e resíduo real não foram medidos.
- P126 trata espera por subprocesso `ip` no loop principal; P131 trata espera da task periódica durante shutdown; P130 trata custo dos snapshots. Este recorte trata a janela de startup antes do loop principal.
- Matriz N/D, revisão humana, fallback de arquitetura e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [Registro dos sinais e sondagem DNS que trata sinais antes dos recursos](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L222-L230)
- [`select!` de sinal no probe DNS](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L430-L461)
- [Criação da tabela NAT e instalação de port forwards](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L539-L555)
- [`NatManager::new` faz o primeiro rebuild da tabela](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L360-L366)
- [Rota e leituras iniciais conntrack](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L555-L590)
- [Adição da rota e tracking quando criada](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/net.rs#L72-L95)
- [Sondagem conntrack em thread blocking](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L180-L212)
- [Valor de `MAX_ABSENT_READS`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/pool.rs#L622-L633)
- [Loop principal e cleanup após sinal](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L734-L847)
- [Cleanup da rota local do pool](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/net.rs#L158-L194)
- [Timeout de parada systemd](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/packaging/systemd/fips-gateway.service#L28-L33)
- [Timeout de parada OpenWrt](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/packaging/openwrt-ipk/files/etc/init.d/fips-gateway#L30-L38)
- [P130: custo das leituras integrais](A00-P130-FIPS-GATEWAY-CONNTRACK-SNAPSHOT-COST-REVIEW-2026-12-12.md)
