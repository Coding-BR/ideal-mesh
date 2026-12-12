# A00 P178 — canal fechado e encerramento da tarefa de garbage cleanup no Freenet

Data: 12/12/2026.

## Objetivo e escopo

Revisar o [PR #6791](https://github.com/freenet/freenet-core/pull/6791), incluído em `v0.2.177`, que corrige o comportamento de `garbage_cleanup_task` quando o canal `new_transactions` fecha. A leitura cobre o ciclo do sender/receiver, a task monitorada, o novo teste e a condição de encerramento.

A fonte foi lida estaticamente no commit `725d894a545d5c80abed12f53253413d800f336f`; o merge correspondente é `8cb6d132e16277fe448988365da173dc6195a76f`. A tag não tem assinatura verificável nesta revisão. A página do PR declara o teste de regressão, mutation checks, 1.194 testes `node::`, clippy e 23 checks; nada foi executado aqui.

## Comportamento do loop

`OpManager` guarda um `mpsc::Sender<Transaction>`; clones também clonam o sender. A task de limpeza recebe o outro lado. Quando todos os senders são destruídos, `recv()` retorna `None` imediatamente em chamadas seguintes. Antes da correção, o branch fazia somente `if let Some(tx)` e ignorava o fechamento: a task continuava o loop com um branch sempre pronto, sem esperar o próximo tick. Em runtime de thread única, isso pode consumir o executor e impedir outros futures de avançar. O gatilho observado é encerramento local do ciclo de vida, não uma mensagem de peer.

Agora o branch `None` registra um `debug!` uma vez e sai do loop. Em seguida, a task aguarda `std::future::pending()`: ela para de ser executável sem terminar. Isso é necessário porque `BackgroundTaskMonitor::wait_for_any_exit` trata o retorno limpo de uma tarefa registrada como saída inesperada e propaga erro ao loop principal. O macro `deterministic_select!` espera o resultado da seleção e executa o corpo do branch fora de `poll_fn`; nesse ponto, `break` sai do loop externo.

## Alcance e limite de ciclo de vida

`NodeP2P` possui `Arc<OpManager>` e `run_node` consome a instância enquanto a task monitorada é observada. Assim, o fechamento do canal é esperado depois da liberação do dono (ou em um host/teste que construa e descarte um `OpManager`), não durante uma operação remota normal. Não há demonstração de alcançabilidade por tráfego de peer.

A task estacionada permanece incompleta até que o runtime a cancele/descarte. A task monitorada e seus argumentos não são liberados por um `return`; a infraestrutura não aborta automaticamente os handles registrados ao deixar de observá-los. Em um runtime que continue vivo depois do Node, o futuro estacionado pode sobreviver ao `OpManager` e reter seus clones de estado. Isso não é uma retenção nova comparada ao loop anterior — que também mantinha a task viva —, mas o encerramento após um runtime reutilizado não foi medido.

## Teste-fonte e validação

O teste novo cria um runtime `current_thread` com relógio pausado, constrói um `OpManager` real, enfileira uma transação para cobrir o branch `Some`, e descarta o manager. Um `sleep` virtual de uma hora só progride se não houver task continuamente pronta. Depois, `wait_for_any_exit` é observado por mais 600 segundos virtuais para garantir que a task estacionou em vez de retornar. Um thread de teste espera até 60 segundos reais pelo resultado.

O teste cobre os dois resultados relevantes: regressão de spin impede o runtime de ficar idle; remoção do `pending()` faz o monitor reportar saída inesperada. Pela leitura estática, se o teste falhar por spin, o timeout provoca panic no thread de teste, mas não cancela nem junta o thread que dirige o runtime; ele pode continuar consumindo CPU até o processo de testes encerrar. Esse custo existe no caminho de falha do teste, não no binário em funcionamento normal. O PR declara mutation checks desses casos, a suíte `node::` e clippy; não foram reproduzidos.

Fontes fixadas:

- [Canal e registro da task no monitor](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/node/op_state_manager.rs#L884-L954)
- [Sender mantido pelo `OpManager`](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/node/op_state_manager.rs#L155-L172) · [clones do sender](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/node/op_state_manager.rs#L480-L493)
- [Loop e branch do canal fechado](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/node/op_state_manager.rs#L3201-L3248) · [estacionamento após o loop](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/node/op_state_manager.rs#L3460-L3466)
- [`deterministic_select!` e execução do branch](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/util/deterministic_select.rs#L153-L204)
- [`NodeP2P` mantém o manager](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/node/p2p_impl.rs#L361-L365) · [run loop e monitor](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/node/p2p_impl.rs#L563-L563)
- [Monitor considera retorno limpo inesperado](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/node/background_task_monitor.rs#L231-L304) · [handles registrados não são abortados ao deixar de observar](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/node/background_task_monitor.rs#L76-L85)
- [Teste de regressão](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/node/op_state_manager.rs#L7472-L7574)
- [PR #6791](https://github.com/freenet/freenet-core/pull/6791)

## Resultado para o Gate A00

A leitura estática confirma a correção do branch fechado: a task deixa de girar e continua registrada sem sinalizar saída inesperada. O caminho é de lifecycle local, sem reachability remota demonstrada. O futuro estacionado permanece vivo até o runtime descartar a task, como o loop anterior também fazia; nenhum efeito de retenção sob runtime reutilizado foi medido. O watchdog de regressão tem thread sem cancelamento explícito no caminho de falha. Nenhuma nota muda; matriz N/D e Gate A00 PENDENTE. Arquitetura do Ideal Mesh, ADRs e snapshots inalterados.
