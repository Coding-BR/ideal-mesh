# A00 P176 — canal fechado e timer de snapshots na telemetria Freenet

Data: 12/12/2026.

## Objetivo e escopo

Revisar o PR [#6805](https://github.com/freenet/freenet-core/pull/6805), incluído em `v0.2.177`, que trata dois caminhos do `TelemetryWorker`: fechamento do canal global de transferências e aritmética do timer opcional de `transport_snapshot`. O escopo inclui a criação/substituição do canal, o `select!` do worker, configuração e clamps do intervalo, e os dois testes-fonte de regressão.

A fonte foi lida estaticamente no commit `725d894a545d5c80abed12f53253413d800f336f` (tag sem assinatura verificável nesta revisão). O PR foi mergeado em 11/12/2026; sua página informa 26 checks e declara 293 testes de `tracing` e clippy. Nenhum script, build, teste, benchmark ou evento de telemetria foi executado aqui. O Tokio está travado em `1.53.1` no `Cargo.lock`; a semântica de ticks tardios foi conferida na fonte dessa versão.

## 1. Fechamento do canal de transferências

`init_transfer_event_channel` cria um canal bounded de 1.000 eventos e substitui o sender global `TRANSFER_EVENT_SENDER`. Quando uma segunda inicialização substitui o sender, o receiver anterior drena eventos já enfileirados e, depois, `recv()` retorna `None` continuamente. Antes do PR, o worker ignorava esse valor e voltava a consultar o canal fechado em cada volta do loop; isso mantinha a task sempre pronta e podia consumir CPU até o runtime parar.

Agora `TelemetryWorker::run` mantém `transfer_events_open`. Ao receber `None`, registra um aviso `info!` uma vez e desativa apenas esse branch, substituindo futuras esperas por uma future pendente. Os branches de comandos, flush periódico e timer de snapshot continuam ativos. Isso evita spin e não encerra o reporter quando só o canal auxiliar de transferências foi fechado.

### Limite de atribuição em processos com vários reporters

O canal de transferências permanece global e tem um único receiver ativo. Uma segunda chamada a `TelemetryReporter::new` substitui o sender. O receiver anterior ainda pode drenar itens já enfileirados; depois que chega a `None`, o worker anterior para de receber novos eventos. O receiver mais recente recebe as transferências subsequentes, e `transfer_event_to_telemetry` as carimba com o `local_peer_id` desse worker. `NodeConfig::build_with_flush_handle` cria um reporter para cada construção elegível e a fonte não impõe um único Node por processo. Portanto, um host que mantenha vários Nodes/reporters ativos pode encaminhar transferências de mais de um Node ao reporter mais recente e atribuí-las ao ID local dele. O PR documenta um reporter por Node e não define o caso de vários Nodes no processo; não verifiquei uso real com essa composição. É uma limitação condicional, não um defeito confirmado no perfil usual de um reporter por processo.

## 2. Timer de `transport_snapshot`

A configuração documenta que `0` desativa snapshots, o padrão é 30 s, valores positivos abaixo de 10 s são elevados a 10 s e o máximo passa a 86.400 s. Antes do PR, `0` era representado por um intervalo de `u64::MAX / 2` segundos. O intervalo usa `MissedTickBehavior::Delay`; no Tokio `1.53.1`, um tick que atrasou mais de 5 ms agenda o próximo como `now + period`. O período enorme podia exceder a faixa de `Instant` e causar panic no worker. Um valor configurado excessivamente grande também chegava sem teto à mesma operação.

O código passa a representar desativação como `None`, não cria intervalo nesse caso e faz `next_transport_snapshot_tick(None)` aguardar indefinidamente. O timer de batch, recepção de comandos e demais tarefas do worker continuam rodando. Períodos positivos são limitados ao intervalo `[10 s, 86.400 s]`, com warning quando há clamp. A documentação da configuração reflete o limite máximo.

O teste-fonte constrói o intervalo, atrasa sua primeira consulta em um segundo e chama o mesmo helper do worker. Na versão Tokio travada, embora o primeiro tick normalmente esteja imediatamente pronto, a consulta tardia compara `now` com o prazo inicial já vencido e `Delay` calcula o próximo prazo com `now + period`; portanto o caso aciona a aritmética relevante. O teste também cobre desativação, clamp inferior e superior e valores grandes. A leitura confirma a intenção do caso de overflow; a suíte não foi executada nesta auditoria.

## Teste-fonte e limites da validação

Foram lidos `crates/core/src/tracing/telemetry.rs`, `crates/core/src/transport/metrics.rs`, a chamada de inicialização em `crates/core/src/node.rs`, a configuração em `crates/core/src/config.rs`, a fonte de `tokio::time::Interval` da versão travada e os dois testes adicionados. O teste de fechamento usa um receiver cujo sender já foi descartado; não integra duas chamadas reais a `TelemetryReporter::new`, então não verifica a atribuição no caso multi-reporter descrito acima.

O helper `run_worker_for_two_virtual_minutes_then_shut_down` executa o worker em thread/runtime separado e falha após 60 s reais. Seu comentário registra que, se o watchdog disparar contra uma task que gira, a thread/runtime ficam vivos até o processo de teste terminar. É custo de uma falha do teste, não comportamento do binário em execução normal.

O PR declara `cargo test -p freenet --lib tracing::` com 293 testes e clippy com `--all-features`; ambos não foram executados aqui. A página do merge mostra 26 checks upstream. Esses resultados são declarações do upstream, não reprodução independente.

Fontes fixadas:

- [Worker, estado do receiver e timer](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/tracing/telemetry.rs#L932-L978)
- [Loop do TelemetryWorker](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/tracing/telemetry.rs#L1625-L1728)
- [Canal global de transferências](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/transport/metrics.rs#L6120-L6137)
- [Criação do reporter por Node](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/node.rs#L1208-L1292)
- [Testes-fonte](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/tracing/telemetry.rs#L11007-L11117)
- [Tokio 1.53.1: cálculo do próximo prazo em `Delay`](https://github.com/tokio-rs/tokio/blob/tokio-1.53.1/tokio/src/time/interval.rs#L329-L342)
- [Tokio 1.53.1: `poll_tick` e ramo de tick atrasado](https://github.com/tokio-rs/tokio/blob/tokio-1.53.1/tokio/src/time/interval.rs#L457-L481)
- [Configuração e limites documentados](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/config.rs#L5680-L5798)
- [PR #6805](https://github.com/freenet/freenet-core/pull/6805)

## Resultado para o Gate A00

A leitura estática confirma que `None` desativa apenas a recepção do canal auxiliar, prevenindo o loop ocupado sem encerrar os demais caminhos do worker. O período `0` deixa de construir um intervalo artificial, e o teto impede o `Instant` receber um período sem limite. Continua a restrição de um receiver global: múltiplos reporters simultâneos podem perder e atribuir incorretamente eventos de transferências, sob essa composição. Nenhuma nota muda; matriz N/D e Gate A00 PENDENTE. Sem mudança de arquitetura no Ideal Mesh; ADRs e snapshots inalterados.
