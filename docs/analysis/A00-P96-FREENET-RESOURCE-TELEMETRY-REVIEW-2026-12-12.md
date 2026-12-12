# A00 P96 — métricas de recursos na telemetria Freenet

## Escopo

Leitura estática de `freenet-core` `v0.2.176`, commit `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`, focada no evento periódico `resource_utilization` do reporter principal. O evento complementa as amostras de operações de contrato e conexão cobertas por P89. Não houve build, teste, acesso ao collector ou tráfego de rede.

## Achado

- `resource_utilization` é um dos 13 tipos periódicos listados no módulo de telemetria. O reporter emite uma amostra no primeiro ciclo de lote e depois a cada seis ciclos, aproximadamente uma vez por minuto ([telemetry.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L483-L533), [emissão](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L1400-L1432)). É evento do reporter principal, separado do pipeline de métricas OTel que P26 descreve como opt-in.
- O envelope atribui a amostra ao `peer_id` local, deixa `transaction_id` vazio e serializa o resultado de `resource_metrics::sample()` como `event_data` ([telemetry.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L1410-L1418)). No endpoint remoto padrão já registrado em P89, os valores ficam associados à identidade/endereço de telemetria do nó.
- O corpo contém RSS e limite de memória, CPU acumulada desde o início, bytes enviados/recebidos acumulados, quantidade atual de caminhos QUIC ativos, falhas acumuladas de autenticação e I/O ao ler segredos de delegates, número agregado de delegates afetados, sinalizador de incompatibilidade da KEK e contadores de escritas recusadas ([resource_metrics.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/node/resource_metrics.rs#L18-L80)). RSS/limite e CPU variam por plataforma; bytes e contadores de falha vêm de métricas locais do processo ([resource_metrics.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/node/resource_metrics.rs#L89-L119)).
- Os comentários do upstream delimitam esses campos como agregados: não incluem conteúdo, identificador de segredo nem nome de delegate. O evento expõe, porém, utilização e pressão de recursos e sinais de falha/incompatibilidade do armazenamento de segredos ligados a um nó ao longo do tempo. Isso amplia a classificação de dados de P89; não é evidência de envio do segredo ou de sua chave.

## Impacto e limites

A frequência fixa e os valores acumulados podem permitir ao operador do coletor inferir mudanças de carga, atividade de transporte, problemas de leitura de segredos e incompatibilidades de KEK por nó. A leitura estática não verificou quem acessa os dados no coletor, retenção, controles administrativos ou se todos os campos são consumidos. Também não demonstra impacto no protocolo ou exposição de segredos.

## Aplicação ao Ideal Mesh

Manter telemetria remota desligada por padrão. Se adotada, classificar métricas operacionais e de falhas de armazenamento de segredo antes da coleta, permitir consentimento explícito por categoria e preferir agregação local quando não houver necessidade de atribuição persistente a uma identidade de nó. P96 é recomendação de revisão, não implementação.

Não muda notas, seleção, requisitos ou snapshots. A matriz continua N/D e o gate A00 permanece PENDENTE.
