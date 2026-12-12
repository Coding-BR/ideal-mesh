# A00 P136 — panic do worker NAT e cleanup da tabela

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** verificar se um panic dentro do worker NAT aciona a exclusão explícita da tabela nftables ou deixa o shutdown apenas detectar a saída do worker.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; ciclo do worker NAT, sinalização de saída, shutdown do gateway, cleanup da tabela e teste-fonte existente. Revisão estática. Nenhum gateway, kernel, Netlink, firewall, build, teste ou tráfego foi executado.

**Riscos do método:** o teste existente usa FakeTable, e não foi identificado um gatilho de panic na implementação NatManager de produção neste recorte. Não se afirma ocorrência de panic, tabela residual no kernel ou impacto em tráfego.

**Interfaces e impacto:** NatTable::apply → loop do worker → encerramento da closure/sinal nat_exit → envio de Stop → NatManager::cleanup. Sem mudança de protocolo, arquitetura ou fonte upstream.

**Aceite:** confirmar onde o panic pode interromper o cleanup, como o gateway toma conhecimento do término, se a tentativa final ainda chega a NatTable::cleanup e o alcance do teste-fonte.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Panic no loop | run_worker chama table.apply(&batch) antes dos branches que tratam Stop e chamam table.cleanup(). Se apply panica sob estratégia de unwind, o fluxo não alcança nenhum desses branches. | O caminho explícito de exclusão não roda nessa saída por panic. Não foi confirmado um panic de produção. |
| Sinal de término | A closure guarda exit_tx em _exit; o próprio comentário diz que ele é descartado quando o loop termina por return ou panic. Isso fecha reports.exit. | O monitor do gateway recebe o término do worker também em caso de panic. |
| Tentativa do gateway | Ao receber nat_exit, o loop registra worker parado, define exit code 1 e sai para o shutdown comum. O shutdown tenta primeiro o cleanup de rede e depois nat_driver.shutdown. | O gateway detecta o encerramento e tenta encerrar o driver; essa ordem, por si só, não apaga a tabela NAT. |
| Stop depois do panic | Durante unwind, o receiver commands_rx do worker é descartado. NatDriver::shutdown retorna WorkerStopped se não consegue enfileirar Stop, antes de receber stopped e do cleanup explícito. | A sequência normal de shutdown não recupera a chamada de NatManager::cleanup nesse caso. |
| Exclusão e teste | A exclusão nftables está em NatManager::cleanup, chamada pelo NatTable::cleanup do worker nos branches Stop. O teste a_worker_panic_is_reported_to_the_driver usa uma FakeTable que panica em apply e verifica término e rejeição de novos comandos; não verifica cleaned. | O teste cobre detecção do panic, não a limpeza da tabela. O estado do kernel não foi examinado. |

A documentação da biblioteca padrão Rust descreve que, com unwind, o panic de uma thread desenrola a pilha e executa destructors; isso não equivale a chamar o método explícito NatTable::cleanup. A revisão não encontrou implementação Drop para NatManager que envie a exclusão nftables.

## Resultado e classificação

**Um panic em NatTable::apply após a thread NAT iniciar pode contornar o cleanup explícito da tabela.** O panic encerra o worker e descarta o sender de nat_exit, que é observado pelo gateway. No shutdown, o driver tenta enviar Stop, mas o receiver já foi descartado; shutdown retorna WorkerStopped antes que o worker pudesse invocar NatManager::cleanup e emitir MsgType::Del.

Esse é um caminho separado de P135: P135 trata falha local de criação da thread antes do worker começar; P136 trata término por panic dentro de worker ativo. O teste-fonte atual confirma a sinalização do panic, porém não mede cleanup. Não foi encontrado, neste recorte, gatilho de panic na implementação de produção; a ocorrência e eventual persistência de regra no kernel não foram observadas. Recuperação por restart depende de um start posterior bem-sucedido, como descrito em P127.

Recomendação para eventual correção upstream: garantir tratamento/cleanup explícito mesmo se a execução do worker panicar e estender o teste injetado para verificar a chamada de cleanup e o resultado reportado ao gateway.

## Limites e próximos passos

- Restrito a panic no worker depois que a thread iniciou; não reavalia a falha de spawn de P135 nem erros retornados normalmente por apply.
- O teste inspecionado não foi executado e usa uma tabela fake. Nenhum gatilho de panic em NatManager real foi estabelecido.
- Sem build, teste, serviço, Netlink, alteração de firewall, tráfego ou inspeção do kernel.
- P127 cobre o timeout/resultado de cleanup em shutdown normal; P135 cobre falha de criação da thread; ambos são caminhos diferentes deste recorte.
- Matriz N/D, revisão humana, fallback de arquitetura e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [NatDriver::start guarda exit_tx na closure e o worker pode terminar por panic](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L1182-L1221)
- [run_worker: apply precede Stop e cleanup; desconexão retorna sem apagar a tabela](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L1270-L1321)
- [shutdown retorna WorkerStopped se não consegue enviar Stop](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L1240-L1263)
- [Monitoramento de nat_exit e shutdown do gateway](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L734-L742) e [cleanup final](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L838-L847)
- [Exclusão nftables em NatManager::cleanup](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L443-L453)
- [Teste de panic: verifica término e rejeição de submit](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L3323-L3347)
- [Rust std::thread: panic com unwind executa destructors; panic=abort tem semântica distinta](https://doc.rust-lang.org/std/thread/index.html#the-threading-model)
- [P127 — cleanup normal/timeout](A00-P127-FIPS-GATEWAY-NAT-CLEANUP-TIMEOUT-REVIEW-2026-12-12.md); [P135 — falha de criação do worker](A00-P135-FIPS-GATEWAY-NAT-WORKER-STARTUP-CLEANUP-REVIEW-2026-12-12.md)
