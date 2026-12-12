# A00 P167 — escopo de push e unregister de delegates no Freenet

Data: 12/12/2026.

## Objetivo, escopo e aceite

Revisar a mudança de isolamento de delegates incluída no Freenet `v0.2.177`, identificando quem pode receber mensagens de saída iniciadas pelo nó, como a identidade do app é atribuída e o que `UnregisterDelegate` efetivamente remove. O foco é o PR upstream [#6821](https://github.com/freenet/freenet-core/pull/6821), integrado à release.

O código foi obtido em checkout somente leitura no commit `725d894a545d5c80abed12f53253413d800f336f`; a release anterior é `v0.2.176`, commit `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`. O objeto da tag `v0.2.177` aponta ao commit indicado, mas `git verify-tag` retornou `no signature found`. A revisão fixa o commit, sem atribuir autenticidade criptográfica à tag.

Foram lidos os caminhos do WebSocket/client API, registro de notificações, seleção de destinatários, persistência da origem de inscrições, executor de delegates e testes correspondentes. Nenhum fonte, script ou binário upstream foi executado. O aceite é separar os controles efetivamente implementados de suas fronteiras de confiança e modos sem persistência.

## Evidências estáticas

| Fronteira | Caminho observado | Conclusão limitada |
|---|---|---|
| Identidade da conexão | O middleware lê `ConnectInfo<SocketAddr>`, deriva `ConnectionScope` do IP de origem e transporta esse valor com o pedido. Endereço ausente resulta em `Remote`. | O corpo do pedido não escolhe `Local`; qualquer caminho que construa `OpenRequest` sem escopo perde a atestação. O controle é de loopback do host, não uma credencial de usuário do sistema. |
| Criação da inscrição de push | No ramo `DelegateOp`, uma conexão `Local` vira `AppIdentity::Local`; `Remote` vira `AppIdentity::Remote`. Só `ApplicationMessages` com canal de notificação cria ou atualiza o registro. O app ID é mantido apenas para registro local; reivindicações remotas são descartadas. | Em nó não hospedado, uma conexão remota ainda pode fazer uma requisição direta `ApplicationMessages` e receber a resposta daquela chamada; não se torna destino de saída assíncrona pelo registro. Esta revisão não avalia todas as permissões de execução de delegates. |
| Entrega de saída iniciada pelo nó | `route_to_apps_for` descarta registros remotos como destinatários e aplica `Recipients`: em modo local, um registro atestado recebe somente se seu app consta no conjunto servido; em modo hospedado, também exige o usuário do run. Registro local sem app ID continua elegível a todas as saídas do nó não hospedado. | O filtro reduz o fan-out entre apps locais identificados. Não é cifragem por app nem política geral para mensagens diretas iniciadas por clientes. |
| Formação do conjunto servido | `served_apps` agrega a origem registrada quando um app criou a inscrição do delegate no contrato, apps com grant `Background` e origens herdadas do delegate pai. Repetir uma inscrição já existente não transfere a origem para outro app. | A associação é mais específica que a chave pública do delegate, que por si só não identifica um app autorizado. |
| Persistência da origem | Com `redb`, a inscrição e sua origem são registradas em uma operação de storage, restauradas no boot e removidas com a inscrição. Uma tabela ilegível falha sem atribuir nova origem. Builds sem a feature `redb` usam helpers duráveis no-op; `row_exists` retorna `false`. | Inscrições anteriores à mudança não têm dono; suas notificações ficam disponíveis somente a clientes locais sem identidade de app até recriação da inscrição. Sem `redb`, a associação não tem persistência equivalente; falhas de gravação preservam funcionamento em memória, sem sobreviver a restart. |
| `UnregisterDelegate` | Conexão não local é recusada. Em modo hospedado, uma conexão local com usuário autenticado recebe `Ok` sem apagar o delegate e a camada de cliente remove os registros daquele usuário para a chave. Em modo não hospedado, app local attested recebe `Ok`, mantém o delegate e limpa suas próprias inscrições; cliente local sem app é quem remove o delegate, estado e inscrições compartilhadas. | O escopo hosted é por usuário, não por app: outro app autenticado como o mesmo usuário pode interromper os registros de push desse usuário para a chave. A operação não remove o código/estado do delegate nesse ramo. O protocolo responde `Ok` em ambas as formas, sem distinguir remoção de simples limpeza de registro. |
| Limites de `Local` | `ConnectionScope` usa o endereço loopback observado pelo servidor. A documentação do tipo diz expressamente que isso não distingue usuários locais e que um reverse proxy co-localizado faz todos os clientes parecerem loopback. | Em um nó não hospedado, clientes sem app ID recebem todas as saídas; o limite de segurança pressupõe que localhost e seus consumidores/proxies são confiáveis para esse tráfego. |

O PR descreve como comportamento conhecido que inscrições persistidas antes da mudança ficam sem dono, uma inscrição criada por run iniciado pelo próprio nó não tem app de origem e uma chamada de unregister por app pode responder `Ok` sem remover o delegate. A origem herdada de um delegate filho é mantida em memória e pode desaparecer em restart/expiração; o próprio código registra essa limitação. Esses casos afetam entrega/continuidade e não demonstram, por si, divulgação remota.

## Testes e evidência de upstream

Os testes-fonte lidos incluem entrega apenas ao app da inscrição (com controle para cliente local sem app), recusa de saída hosted sem usuário, unregister hosted sem remover delegate/segredos, unregister de app sem apagar o delegate, recusa remota e persistência/restore de origem em `redb`. O texto do PR informa `cargo test -p freenet --lib`: 11.651 testes passaram. Isso é uma declaração da revisão upstream; não foi reproduzida neste trabalho. Nenhum teste foi executado nesta leitura.

## Resultado e limites

A mudança de `v0.2.177` acrescenta controles verificáveis de destinatário para pushes iniciados pelo nó e impede que um app local attested remova o delegate compartilhado. Este recorte não confirmou uma nova falha explorável. Também não estabelece isolamento completo entre processos locais: loopback não prova usuário, tokenless local recebe todos os pushes no modo não hospedado, e o modo hospedado limpa inscrições por usuário. A associação app→inscrição tem limites de migração e de backend descritos acima.

Para o Ideal Mesh, o resultado é evidência parcial de um padrão de autorização de notificações, não uma base aprovada para IPC local. Se uma implementação própria precisar separar usuários ou apps na mesma máquina, o requisito deve usar identidade do sistema/IPC autenticado e definir proxy confiável explicitamente, em vez de tratar loopback como identidade de usuário. Exigir ainda uma política de migração para registros sem proprietário e semântica comum de persistência entre backends.

- Revisão estática dos trechos fixados e leitura dos testes; nenhum teste executado.
- Sem build, fuzzing, rede, harness de proxy, revisão dinâmica de hosted mode ou confirmação em instalação real.
- A tag `v0.2.177` é anotada, mas sem assinatura verificável nesta checkout.
- Nenhuma nota, dependência ou decisão de adoção muda; matriz continua N/D e Gate A00 PENDENTE.
- Sem mudança arquitetural no Ideal Mesh; ADRs e snapshots ficam inalterados.

## Fontes fixadas

- [Release Freenet v0.2.177](https://github.com/freenet/freenet-core/releases/tag/v0.2.177) · [PR #6821 e escopo declarado](https://github.com/freenet/freenet-core/pull/6821)
- [Escopo de conexão e escopo de registro no middleware](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/client_events/websocket.rs#L1408-L1502) · [tipo `ConnectionScope`](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/client_events/types.rs#L179-L220)
- [Registro e limpeza de inscrições no client API](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/client_events.rs#L2128-L2200) · [remoção pós-resposta por usuário/app](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/client_events.rs#L2328-L2352)
- [Roteamento por destinatários](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/contract/delegate_app_registry.rs#L385-L558) · [conjunto servido e destinatários hosted](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/contract.rs#L5950-L6100)
- [Regras do executor para unregister](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/contract/executor/runtime/delegates.rs#L347-L425) · [registro/persistência de origem](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/delegate_subscriptions.rs#L220-L300) · [gravação atômica em redb](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/contract/storages/redb.rs#L3217-L3265) · [helpers `redb` e backend sem persistência](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/delegate_subscriptions.rs#L1070-L1185)
- [Testes de unregister](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/contract/executor/runtime/unregister_tests.rs#L835-L900) · [teste de entrega por app](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/contract.rs#L19920-L20030) · [testes de origem persistida](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/delegate_subscriptions.rs#L2260-L2475)
