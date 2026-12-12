# A00 P175 — backpressure entre eventos e comandos de conexão no Freenet

Data: 12/12/2026.

## Objetivo e escopo

Revisar o PR [#6786](https://github.com/freenet/freenet-core/pull/6786), incluído na release v0.2.177, sobre o listener de conexão que aguarda espaço no canal global `conn_events` enquanto o event loop envia comandos pela fila da conexão. O recorte cobre `hand_over_conn_event`, `peer_connection_listener`, `notify_transport_closed`, contabilização de comandos após fechamento e os caminhos de envio `NetMessage`, `StreamSend` e `PipeStream` que aguardam vaga na fila por até 500 ms.

A fonte foi lida estaticamente no commit `725d894a545d5c80abed12f53253413d800f336f` (tag `v0.2.177`, sem assinatura verificável nesta auditoria). A página do PR registra merge em 10/12/2026 via `bb93f34`, a partir do head `8bd6175`. O canal global é limitado a 1.024 eventos; a fila de comandos por peer é limitada a 128 itens. Nenhum script, build, teste ou tráfego foi executado.

## Problema e mudança observada

Antes da mudança, o listener aguardava `conn_events.send().await` ao entregar um frame recebido. Se o canal global estivesse cheio, o listener deixava de retirar comandos de sua fila. O event loop, por sua vez, podia esperar até 500 ms por espaço nessa fila por peer. Com ambas as filas cheias, o produtor do evento aguardava o event loop enquanto o event loop aguardava o listener; envios subsequentes podiam consumir o timeout inteiro.

O novo `hand_over_conn_event` tenta obter vaga imediatamente. Se o canal estiver cheio, cria uma única future `reserve()` pinada e a mantém durante toda a espera. Um `select!` enviesado primeiro para a reserva permite que o listener também retire comandos de saída, um por vez, enquanto aguarda. O envio de cada comando termina antes de retirar o próximo. A future de reserva não é descartada entre iterações, preservando a posição na fila de espera.

Frames recebidos, aviso de primeiro frame nativo e aviso de fechamento passam pelo mesmo helper. Enquanto o evento atual não for entregue, o listener não lê outro frame; quando um primeiro-frame está pendente, ele é entregue antes do frame recebido. Isso conserva a ordem de entrada e limita a um evento retido por listener, mantendo backpressure sobre a conexão.

## Encerramento e falhas

Se um comando fechar a conexão durante a espera, o evento já retido ainda é entregue antes do aviso `TransportClosed`. Os comandos seguintes recebem a passagem best-effort existente: são tentados em ordem até uma falha; os restantes são descartados. Com a conexão já fechada, comandos retirados durante a espera são descartados diretamente. `report_dropped_commands` fecha a fila de saída, conta os itens que ainda estavam nela e emite um único resumo por listener. Se o receptor de `conn_events` desaparecer, o listener termina após tentar drenar o que ainda pode enviar.

Para `StreamSend`, descartar o comando também descarta seu `completion_tx`; o chamador observa que a transmissão não foi entregue e libera o permit correspondente. Os testes-fonte cobrem esse comportamento, o transporte fechado e erros transitórios sem encerramento.

A leitura estática dos caminhos não indicou reordenação nem dupla contagem nos encerramentos revisados. Os testes adicionados também exercitam fila cheia, ordem entre listeners concorrentes, fechamento durante a espera, fechamento dos canais, contagem de drops e o caminho do primeiro frame nativo. Isso descreve o código e a intenção das verificações, não prova comportamento em runtime nesta revisão.

## Riscos e limites residuais

1. **Envio de transporte pode prolongar a espera:** ao retirar um comando durante o hand-over, o listener aguarda `handle_peer_channel_message(...).await` antes de voltar a observar `reserve()` ou a fila. Se o envio no transporte ficar bloqueado, a entrega do evento retido e o consumo de comandos param até esse envio retornar. O timeout de 500 ms no event loop limita a espera por espaço na fila do peer, não estabelece, neste helper, um deadline para o envio de transporte já iniciado.
2. **Recepção e manutenção do transporte pausadas:** durante o hand-over, `conn.recv()` não é consultado. A própria fonte registra que o processamento de ACK/reenvio dessa conexão pausa enquanto o listener envia comandos. O código anterior também podia ficar aguardando um envio de saída no loop principal; o PR remove a dependência circular das duas filas, mas não elimina essa espera por transporte.
3. **Backpressure de entrada intencional:** cada listener mantém seu evento atual em memória e não lê frames adicionais até conseguir entregá-lo. A fila global de 1.024 eventos e a fila por peer de 128 comandos são limitadas, mas não houve medição de latência, memória agregada ou comportamento com muitos peers simultaneamente bloqueados.
4. **Sem validação dinâmica independente:** não foi executada a suíte, não houve mutação dos testes, benchmark, simulação de congestão nem reprodução do deadlock anterior. A causa e a correção foram confrontadas com o fluxo de código e os testes-fonte, não com uma execução local.

## Testes-fonte e declarações upstream

Foram lidos o helper e os caminhos de envio/encerramento em `crates/core/src/node/network_bridge/p2p_protoc.rs`, a capacidade da fila por peer em `p2p_protoc/connection_lifecycle.rs` e os 16 testes em `p2p_protoc/listener_backpressure_tests.rs`. Os testes não foram executados.

O PR declara 16 testes novos, repetição de 30 rodadas para os testes do listener, `cargo fmt --check`, clippy e 716 testes de biblioteca do módulo `network_bridge`; a página registra 23 checks aprovados no merge. São resultados informados pelo upstream, não reproduzidos aqui.

Fontes fixadas:

- [Listener e filas de eventos](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/node/network_bridge/p2p_protoc.rs)
- [Criação da fila de saída por peer](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/node/network_bridge/p2p_protoc/connection_lifecycle.rs)
- [Testes-fonte do listener](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/node/network_bridge/p2p_protoc/listener_backpressure_tests.rs)
- [PR #6786](https://github.com/freenet/freenet-core/pull/6786)

## Resultado para o Gate A00

O recorte confirma uma correção estática coerente para o ciclo de backpressure: o listener continua drenando a fila de saída enquanto espera espaço para entregar o evento e preserva a ordem em ambos os canais. O envio de transporte lento ainda pausa a leitura da conexão e pode bloquear o hand-over; não foi observada falha dinâmica nesta revisão. Nenhuma nota muda, matriz N/D e Gate A00 PENDENTE. Não há mudança de arquitetura no Ideal Mesh; ADRs e snapshots permanecem inalterados.