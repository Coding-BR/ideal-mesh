# A00 P177 — telemetria de rejeições CONNECT e conexões transitórias no Freenet

Data: 12/12/2026.

## Objetivo e escopo

Revisar o [PR #6815](https://github.com/freenet/freenet-core/pull/6815), incluído no Freenet `v0.2.177`. A mudança acrescenta contadores de rejeição de CONNECT e um gauge de conexões transitórias a gateways ao evento existente `router_snapshot`.

A fonte foi lida estaticamente no commit `725d894a545d5c80abed12f53253413d800f336f`; a mudança entrou por `cbf01412fd24cbc1b1e3e8df24e6679a56cca279`. A tag não tem assinatura verificável nesta revisão. A página do PR registra 23 checks aprovados e declara testes, `cargo fmt` e clippy; nada foi executado aqui.

## Campos e semântica

`RouterSnapshotInfo` recebe três campos `Option<u64>` com `serde(default)`, sem novo tipo de evento. O espelho manual do JSON inclui os três. O snapshot é montado a cada cinco minutos, e `NetEventLog::router_snapshot` usa o `peer_id` local existente e `Transaction::NULL`.

- `connect_rejected_received_total`: contador atômico de processo, incrementado quando este nó recebe uma mensagem explícita `ConnectMsg::Rejected` para um CONNECT que iniciou. Soma tentativas desde o início do processo, zera após reinício, e inclui CONNECTs de manutenção enquanto o nó já está saudável. A mensagem não carrega o motivo da rejeição; o campo não permite distingui-lo.
- `connect_rejected_while_isolated_total`: subconjunto contado quando `connection_count() == 0` no ponto de recebimento. O snapshot lê os dois atomics separadamente, portanto uma atualização concorrente pode aparecer apenas no contador total naquele ciclo.
- `transient_gateway_connections`: gauge atual, calculado percorrendo conexões transitórias e comparando seus endereços normalizados com os gateways configurados. Com `ring_connections == 0`, um valor positivo indica conexão somente transitória a gateway no instante observado. Não mede duração; uma transição entre snapshots pode não aparecer.

Os campos novos não incluem endereço, chave ou identificador de peer em seu próprio valor. Ainda assim, o evento existente leva o `peer_id` local; com snapshots a cada cinco minutos, os contadores e o gauge revelam, por nó, rejeições de conexão e estado de alcance a gateways quando a telemetria está ativa. A mudança amplia o perfil operacional associado ao peer. Acesso e retenção do collector não foram verificados; as observações anteriores sobre o transporte da telemetria em [P89](A00-P89-FREENET-TELEMETRY-PAYLOAD-REVIEW-2026-12-11.md) continuam aplicáveis.

## Limites estáticos e testes-fonte

Os dois contadores são `static` no processo, não pertencem a uma instância de `Node`. Se um processo hospedar mais de um Node, cada snapshot pode exportar os mesmos totais agregados sob o `peer_id` local daquela instância. Essa composição é condicional; não foi verificado uso real com múltiplos Nodes.

O teste `record_counts_total_and_isolated_separately` compara deltas exatos dos atomics globais sem sincronização ou reset. Há testes de conexão na mesma crate que exercitam `drive_client_connect` com `ConnectMsg::Rejected`; se esse caminho e o teste de contador rodarem simultaneamente no mesmo processo, uma atualização alheia pode alterar os deltas observados. É uma possibilidade de flakiness em execução paralela, não reproduzida aqui. O teste de ligação no ponto de recebimento usa leitura textual do fonte; os testes do gauge e do espelho JSON também verificam comportamentos mais diretamente.

O teste-fonte de `transient_gateway_count` cobre endereço IPv4-mapped, gateway, endereço alheio, contagem vazia e remoção. O teste do espelho JSON verifica os três valores e a desserialização de dados antigos sem os campos. Esses testes foram lidos, não executados. O PR declara checks aprovados; não constituem reprodução independente.

Fontes fixadas:

- [Definição e uso dos contadores](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/node/join_failure.rs#L1-L50)
- [Ponto de recebimento de `Rejected`](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/operations/connect/op_ctx_task.rs#L1180-L1191)
- [Campos e semântica serializada](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/router.rs#L1147-L1165)
- [Cadência de snapshot e exportação](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/ring.rs#L1091-L1096) · [preenchimento dos campos](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/ring.rs#L2488-L2498)
- [Contagem de transientes para gateways](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/ring/connection_manager.rs#L3157-L3167) · [teste-fonte](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/ring/connection_manager.rs#L5669-L5692)
- [Peer ID no envelope do snapshot](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/tracing/register.rs#L1159-L1169) · [espelho JSON e compatibilidade](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/tracing/telemetry.rs#L4838-L4851)
- [Teste de concorrência potencial nos contadores](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/node/join_failure.rs#L69-L85) · [testes com rejeição na mesma crate](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/operations/connect/op_ctx_task.rs#L6334-L6391)
- [PR #6815](https://github.com/freenet/freenet-core/pull/6815)

## Resultado para o Gate A00

A alteração exporta três medidas agregadas em snapshots já associados ao peer local. Os campos não carregam endereços ou chaves, mas revelam estado de reachability quando correlacionados com o envelope do evento. Há dois limites condicionais: os atomics agregam instâncias de Node no mesmo processo, e um teste de delta exato pode competir com testes paralelos que percorrem o caminho de rejeição. Nenhuma nota muda; matriz N/D e Gate A00 PENDENTE. A arquitetura do Ideal Mesh não muda; ADRs e snapshots inalterados.
