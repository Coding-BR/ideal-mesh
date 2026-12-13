# A00 P209 — efeito RPC do replay de envelope Veilid em AppMessage

Data: 13/12/2026.

## Objetivo, escopo e método

Complementar o P208 rastreando o que acontece quando um envelope admitido pelo filtro chega ao RPC do Veilid. A análise verifica se um statement `AppMessage` repetido é filtrado por `op_id` antes de alcançar o callback da aplicação. O release `v0.5.8` foi lido no commit `759da70be95497cfaa2e0bb8c122b16c8cac449e`; o `main` consultado foi `0ec4c66b74c44a53eb7365f0ec3140184c45e1e3`. Os blobs de `rpc_processor/mod.rs`, `rpc_worker.rs`, `rpc_app_message.rs` e `coders/operations/operation.rs` são idênticos nos dois SHAs. Revisão estática e somente leitura; sem build, testes, tráfego ou alteração upstream.

## Evidências

| Etapa | Evidência no código fixado | Limite |
|---|---|---|
| Enfileiramento e processamento | O worker consome cada `RPCWorkerRequestKind::Message` chamando `process_rpc_message`. [Worker](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/rpc_processor/rpc_worker.rs#L75-L85) | A fila não é, por si só, prova sobre todo controle de duplicata do RPC. |
| Validação por operação | `validate_rpc_operation_inner` consulta `waiting_rpc_table` quando a operação é `Answer`; para os demais tipos, usa `question_context = None` e chama `operation.validate`. [Validação RPC](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/rpc_processor/mod.rs#L2559-L2582) | Neste caminho de validação não há consulta de deduplicação de statements por `op_id`; não generalizo a conclusão para todos os handlers/serviços. |
| Despacho do statement | `process_rpc_message` despacha `RPCStatementDetail::AppMessage` diretamente para `process_app_message`. [Despacho RPC](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/rpc_processor/mod.rs#L2827-L2844) | Um pacote ainda precisa passar pelas validações normais e pelo filtro de envelope/rede. |
| Entrega à aplicação | O handler extrai o conteúdo e emite `VeilidUpdate::AppMessage`, construindo `VeilidAppMessage` com remetente, rota e bytes da mensagem. [Handler AppMessage](https://gitlab.com/veilid/veilid/-/blob/759da70be95497cfaa2e0bb8c122b16c8cac449e/veilid-core/src/rpc_processor/rpc_app_message.rs#L85-L93) | `op_id` não faz parte dos argumentos entregues por esse callback. O comportamento e a idempotência do consumidor da aplicação não foram examinados. |

## Resultado e alcance

Se o mesmo envelope for admitido novamente pelo cenário de eviction descrito em P208, e continuar válido nas verificações RPC, o caminho examinado não deduplica esse statement por `op_id`: `AppMessage` é despachado ao handler e o handler emite novamente o callback `VeilidUpdate::AppMessage`. Portanto, a conclusão de P208 pode ser estendida do ingresso do envelope até a notificação do app para esse tipo de statement.

Isso demonstra repetição potencial da notificação, não repetição comprovada de efeito de negócio. A aplicação pode descartar mensagens repetidas ou executar operação idempotente; tal comportamento fica fora do Veilid-core e não foi auditado. O achado não prova que Questions, outros Statements ou todos os RPCs careçam de proteção; a validação correlaciona Answers a waiters, e cada handler requer análise própria.

Não se altera o impacto documentado em Ideal Mesh: o runtime ainda não implementa rede. Nenhuma classificação de severidade, nota de candidato ou decisão de adoção muda. Veilid permanece candidato sem aprovação, e Gate A00 segue pendente.

## Limites

Revisão estática dos arquivos fixados em `v0.5.8`, com comparação por blob dos quatro arquivos RPC no `main` consultado. Não houve reprodução de eviction/replay, build, execução de testes, tráfego, análise de todos os handlers ou avaliação de consumidores downstream. O callback repetido é condicionado à reaceitação do envelope de P208 e à aceitação das demais validações.
