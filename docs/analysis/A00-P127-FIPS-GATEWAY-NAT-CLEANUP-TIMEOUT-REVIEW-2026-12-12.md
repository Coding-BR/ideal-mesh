# A00 P127 — resultado do timeout de cleanup NAT no gateway FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** verificar se a saída do gateway distingue cleanup confirmado da tabela nftables que excede o prazo de shutdown ou cuja confirmação não chega.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; `NatDriver::shutdown`, worker NAT, `fips-gateway` e testes-fonte relacionados. Leitura estática; nenhum gateway, Netlink, regra nftables ou tráfego foi executado.

**Riscos do método:** não foi observado estado do kernel depois de timeout, nem reinício ou parada real. A tabela residual depende de cleanup não terminar antes de o processo sair; não se afirma impacto em tráfego.

**Interfaces e impacto:** canal de comando do worker, confirmação de cleanup, timeout `NAT_STOP_TIMEOUT`, log/exit do gateway e tabela nftables compartilhada pelo processo. Sem mudança de protocolo, arquitetura ou fonte upstream.

**Aceite:** seguir Stop → `table.cleanup()` → espera limitada → retorno do driver → log/exit; conferir teste-fonte e limitar a conclusão ao que não é confirmado após timeout.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Operação de cleanup | Ao receber `Stop`, o worker chama `table.cleanup()` e envia o resultado pelo canal `stopped`. `NatManager::cleanup` envia remoção da tabela via `Batch::send`. | O caminho tem resultado explícito quando cleanup termina e é reportado pelo worker. O transporte/dependência já está analisado em P110/P112. |
| Espera limitada | `NAT_STOP_TIMEOUT` vale 10 s, comentário associa o valor a dois ACK waits. `NatDriver::shutdown` envia `Stop` e chama `stopped.recv_timeout(timeout)`. | O processo não espera indefinidamente pela confirmação do worker. |
| Timeout/desconexão | Todo `Err(_)` de `recv_timeout` entra no mesmo ramo: registra warning “NAT worker did not finish deleting the table in time” e retorna `Ok(())`. O comentário diz que o worker fica em segundo plano e que o próximo start substitui a tabela no rebuild. | O chamador não consegue distinguir cleanup concluído de timeout ou canal desconectado por esse `Result`. Se não houver novo start, a fonte não confirma que a tabela foi removida. |
| Resultado no gateway | Se cleanup retorna `Err`, o binário emite warning mas não muda `exit_code`; em todo caso registra `shutdown complete`. Se `recv_timeout` expira ou desconecta, `NatDriver` devolve `Ok(())`, embora emita warning próprio no ramo comum de timeout. | A mensagem final não distingue remoção confirmada, erro de cleanup ou ausência de confirmação; após parada normal, o processo pode ainda sair com código zero nos dois casos não limpos. |
| Teste-fonte | `stop_runs_cleanup_and_reports_it` verifica erro no nível do driver. `stop_returns_after_the_timeout_when_the_worker_hangs` usa cleanup falso que dorme 3 s, chama shutdown com 100 ms e verifica que retorna antes de 2 s, mas descarta o resultado (`let _ = ...`). | Testes-fonte cobrem resultado de erro e duração limitada no worker fake; não verificam log/exit do binário nem persistência da tabela real. Nenhum teste foi executado. |

## Resultado e classificação

**O resultado do cleanup não governa a conclusão reportada pelo gateway.** Se a confirmação do worker não chegar em 10 s, `NatDriver::shutdown` retorna `Ok(())` em vez de propagar estado pendente; o mesmo ramo cobre desconexão do canal. Se o worker confirmar `Err` de cleanup, o binário emite warning, mas não altera o código de saída. Em todos os casos ele registra “shutdown complete”; numa parada normal, os dois caminhos não limpos podem terminar com código zero. O comentário explica a escolha pelo rebuild no próximo start, mas uma parada sem restart não tem essa recuperação implícita; não há prova estática de que a tabela foi apagada quando falta confirmação ou cleanup falha.

O risco é de observabilidade e estado residual de firewall após cleanup lento ou worker que encerra sem confirmação. Não foi verificada tabela remanescente, regra efetiva, tráfego aceito ou impacto de segurança no host. O aviso interno reduz, mas não elimina, a ambiguidade da mensagem final e do exit code. P126 trata o atraso anterior na espera por proxy NDP; P112 trata o invariante/lifetime de `rustables::Batch`, causas distintas.

Manter um shutdown limitado, mas expor separadamente `clean`, `cleanup failed`, `timed out` e `worker disconnected`; fazer o gateway refletir qualquer resultado não limpo no exit/log final. Definir quando o rebuild futuro é garantia aceitável e quando operação manual é necessária. Completar teste com resultado, log/exit e estado fake da tabela após erro/timeout/desconexão.

## Limites e próximos passos

- Restrito ao worker e ao estado da tabela nftables do gateway FIPS no SHA indicado.
- Sem build, testes, Netlink, daemon, alteração de firewall, tráfego ou inspeção do kernel.
- Verificar em laboratório se a tabela persiste quando cleanup excede o limite e como cada serviço reinicia/substitui a tabela.
- Matriz N/D, revisão humana, fallback e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [Timeout e retorno do `NatDriver::shutdown`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L86-L87)
- [Worker chama cleanup e confirma Stop](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L1290-L1312)
- [`shutdown` retorna Ok no erro da espera limitada](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L1244-L1262)
- [Remoção da tabela em `NatManager::cleanup`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L444-L454)
- [Gateway só avisa Err e depois registra shutdown concluído](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L839-L847)
- [Teste fake de timeout descarta o resultado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L3308-L3321)
- [P112 — análise separada do `Batch::send` em cleanup](A00-P112-FIPS-RUSTABLES-BATCH-LIFETIME-REVIEW-2026-12-12.md)
