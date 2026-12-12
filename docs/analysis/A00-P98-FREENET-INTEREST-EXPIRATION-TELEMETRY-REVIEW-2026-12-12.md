# A00 P98 — relação contrato-peer em eventos de expiração Freenet

## Escopo

Leitura estática de `freenet-core` `v0.2.176`, commit `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`, limitada ao evento standalone `interest_expired` e ao snapshot relacionado de saúde das assinaturas. Sem build, teste, rede ou acesso ao collector.

## Achado

- A rotina faz uma varredura de interesses a cada 60 segundos, após um atraso inicial aleatório de 10–30 segundos. Para cada entrada expirada, chama `send_standalone_event("interest_expired", ...)` com `contract` e a representação textual de `peer` ([interest.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/ring/interest.rs#L84-L84), [varredura e emissão](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/ring/interest.rs#L3670-L3730)).
- O comentário do produtor de telemetria esclarece que `interest_expired` é emitido por interesse expirado, não uma vez por timer; por isso fica fora de `PERIODIC_EVENT_TYPES` e continua como evento operacional, sujeito ao limite compartilhado de 10 eventos por segundo ([telemetry.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L517-L562), [prioridade e limite](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L678-L685), [cap operacional](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L921-L925)). Em uma varredura com muitas expirações, o limite pode restringir quantos eventos entram no lote.
- A função chamada não fornece `peer_id` do nó. O envelope standalone fica com `peer_id` e `transaction_id` vazios, e os dois valores de interesse permanecem no `event_data` ([construtor standalone](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L835-L905)). Isso reduz a atribuição explícita no nível da aplicação; não remove timestamp nem o endereço de origem observável no transporte.
- O evento periódico vizinho `subscription_health_snapshot` usa somente contagens de contratos, entradas e expirações, sem IDs individuais. Ele é uma medição diferente do evento por entrada descrito acima ([interest.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/ring/interest.rs#L3719-L3730)).

## Impacto e limites

O evento expõe a relação entre um contrato e um peer quando o interesse expira. Não há `peer_id` local explícito no envelope, mas o timestamp e o transporte podem permitir correlação com a origem; no endpoint remoto HTTP padrão descrito em P89, o conteúdo do evento também fica legível no caminho. O código consultado não demonstra que todas as expirações chegam ao collector, por causa do limite operacional, nem informa retenção ou controles do collector. Não é evidência de envio do estado do contrato ou de operação não autorizada.

## Aplicação ao Ideal Mesh

Tratar relações entre serviços e peers como metadados sensíveis. Telemetria remota deve ficar desligada por padrão; eventos por entidade precisam de justificativa e consentimento próprios. Para medição de saúde, preferir os contadores agregados sem identificadores individuais. P98 é recomendação de revisão, não implementação.

Sem mudança de arquitetura, nota, seleção ou snapshot. A matriz continua N/D e o gate A00 permanece PENDENTE.
