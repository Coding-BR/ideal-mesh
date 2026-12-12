# A00 P135 — falha ao criar a thread NAT contorna o cleanup da tabela

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** seguir a inicialização do worker NAT quando a criação de sua thread falha, verificando se o gateway ainda consegue excluir a tabela nftables que já foi instalada.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; instalação NAT/rota, `NatDriver::start`, encerramento do driver, limpeza explícita de tabela e testes-fonte. Leitura estática; nenhum erro de criação de thread foi provocado, e nenhum gateway, kernel, Netlink, firewall, build, teste ou tráfego foi executado.

**Riscos do método:** a consequência no kernel não foi observada. O caminho depende de falha local ao criar uma thread do SO depois que os recursos NAT já foram instalados.

**Interfaces e impacto:** criação da tabela nftables → rota do pool → `std::thread::Builder::spawn` → sinal de término NAT → shutdown do gateway → remoção da tabela. Sem mudança de protocolo, arquitetura ou fonte upstream.

**Aceite:** confirmar a ordem dos efeitos, a posse do manager na closure, o tratamento do erro de spawn, o comportamento de `shutdown` sem receiver e se algum cleanup explícito ainda alcança a tabela.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Recursos antes do worker | O binário cria `NatManager` e tabela, aplica port-forwards, adiciona a rota e faz as leituras/salvamento iniciais antes de chamar `NatDriver::start(Box::new(nat_mgr))`. | A tentativa de criar a thread ocorre depois de instalar estado NAT e rota; este recorte não trata falha no próprio `NatManager::new`. |
| Falha de `spawn` | `NatDriver::start` move a tabela, o receiver de comandos e o sender `exit_tx` para a closure de `Builder::spawn`. Se `spawn` retorna erro do SO, o branch registra erro e guarda `worker = None`, mas ainda devolve o driver e os receivers. O contrato da biblioteca padrão retorna `io::Result` em falha de criação; na implementação, `Thread::new(..., init)?` abandona e descarta a closure que contém a tabela. | Não há manager recuperável no chamador desse branch, e o canal de comandos perde seu receiver. O sender do relatório de saída também é descartado. |
| Detecção pelo gateway | O receiver `nat_exit` é selecionado no loop principal. Quando termina, o gateway registra worker parado, define exit code 1 e sai do loop para a sequência normal de shutdown. | A falha de spawn é destinada a parar o gateway; a saída não executa cleanup dentro do branch de erro de `NatDriver::start`. |
| Tentativa final de Stop | O shutdown do binário executa primeiro `net_setup.cleanup()` e depois chama `nat_driver.shutdown(...)`. Se `commands.send(Stop)` falha porque o receiver foi descartado com a closure, `shutdown` retorna `WorkerStopped` imediatamente, antes de aguardar `stopped` ou chamar `NatManager::cleanup`. | A rota que esta instância controla ainda recebe sua tentativa de remoção; a tabela NAT não recebe uma chamada explícita de exclusão nesse caminho. |
| Cleanup explícito e teste-fonte | A exclusão da tabela está em `NatManager::cleanup`, que envia `MsgType::Del`. O teste `a_dropped_driver_ends_its_worker` confirma que descartar um driver não executa `cleanup`; não foi localizado teste que injete erro de spawn em `NatDriver::start`. | O drop da closure/driver não é demonstrado como cleanup do estado do kernel. Não se conclui que uma tabela residual foi observada. |

## Resultado e classificação

**A falha local de criação da thread NAT deixa o cleanup explícito da tabela inacessível.** O manager é movido para a closure de `Builder::spawn`; se o SO rejeitar a criação da thread, a closure é descartada. O gateway recebe o fim do canal `nat_exit` e inicia o shutdown, mas o envio de Stop falha porque o receiver de comandos também foi descartado. `NatDriver::shutdown` retorna `WorkerStopped` nesse ponto e não chega ao `NatManager::cleanup` que enviaria a exclusão da tabela.

Como a tabela NAT e a rota já foram instaladas antes dessa criação de thread, a tabela pode permanecer no kernel sem o worker que a gerenciaria. O gateway sai com erro; a rota de propriedade desta instância ainda passa pelo cleanup de rede. Um start posterior pode reconstruir a tabela conforme a estratégia descrita em P127, mas isso depende de novo start bem-sucedido. Não foi observado erro de thread, tabela residual, tráfego afetado ou exposição remota.

Manter um caminho de ownership que permita ao chamador recuperar a tabela em caso de falha no spawn ou executar cleanup explícito nesse branch. Cobrir a falha com injeção de spawn e `NatTable` fake, verificando chamada de cleanup, resultado do shutdown, código de saída e estado simulado da tabela.

## Limites e próximos passos

- Restrito à falha de criação do worker NAT; não cobre panic depois que a thread iniciou, falha do rebuild, nem todos os caminhos de restart.
- A falha de criação é local ao SO; nenhuma frequência, causa específica ou gatilho remoto foi verificado.
- Sem build, teste, serviço, Netlink, alteração de firewall, tráfego ou inspeção do kernel.
- P127 cobre o resultado de cleanup depois que um worker processa Stop; P134 cobre rollback direto antes do worker; P135 cobre falha na própria criação do worker após a instalação NAT.
- Matriz N/D, revisão humana, fallback de arquitetura e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [Criação da tabela/rota e chamada de `NatDriver::start`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L539-L600)
- [Closure de spawn, erro de criação e `NatDriver` retornado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L1182-L1221)
- [Tratamento de `nat_exit` e cleanup final do gateway](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L734-L846)
- [`shutdown` retorna `WorkerStopped` quando Stop não pode ser enviado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L1240-L1263)
- [Cleanup explícito da tabela NAT](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L443-L453)
- [Teste de driver descartado sem cleanup](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L3349-L3363)
- [Rust `Builder::spawn`: erro ao criar thread no SO](https://doc.rust-lang.org/std/thread/struct.Builder.html#method.spawn) e [implementação que descarta `init` ao retornar erro](https://doc.rust-lang.org/src/std/thread/lifecycle.rs.html#107-123)
- [P127 — confirmação e recuperação no próximo start](A00-P127-FIPS-GATEWAY-NAT-CLEANUP-TIMEOUT-REVIEW-2026-12-12.md); [P134 — rollback direto antes do worker](A00-P134-FIPS-GATEWAY-STARTUP-NAT-ROLLBACK-ERROR-REVIEW-2026-12-12.md)
