# A00 P141 — confirmação de gravação no Kademlia com filtragem

Data: 12/12/2026.

## Objetivo e escopo

Revisar estaticamente a semântica de confirmação de `PUT_VALUE` quando o comportamento Kademlia do rust-libp2p `v0.57.1`, commit `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`, usa `StoreInserts::FilterBoth`. O foco é a relação entre decisão de armazenamento pela aplicação e sucesso de quorum reportado a quem chama `put_record`, incluindo o caminho especial de records que alegam ter o nó local como publisher. Código e testes-fonte foram lidos, não executados.

## Evidências

### O modo filtrado deixa o armazenamento a cargo da aplicação

`StoreInserts::FilterBoth` gera `InboundRequest::PutRecord` com o `Record`; a documentação diz que a aplicação deve chamar `RecordStore::put` quando considerar o conteúdo válido. Não existe no evento um resultado de aceitação ou rejeição que a aplicação devolva ao protocolo. O modo padrão da configuração continua `Unfiltered`. [Modo e contrato](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/behaviour.rs#L157-L172) · [Evento inbound](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/behaviour.rs#L2888-L2901)

### O ACK não depende da decisão da aplicação

Em `record_received`, o braço `FilterBoth` enfileira o evento para a aplicação. Depois do `match`, o comportamento enfileira `HandlerIn::PutRecordRes` sem esperar que a aplicação valide ou grave o registro. Ao receber essa resposta, o originador chama `query.on_success` e adiciona o peer à lista de sucessos; `put_record` emite `Ok` quando essa lista atinge o quorum configurado. [Emissão do evento e resposta](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/behaviour.rs#L1922-L1950) · [Resposta contada como sucesso](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/behaviour.rs#L2516-L2528) · [Resultado por quorum](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/behaviour.rs#L1654-L1672)

O teste-fonte `put_record` cobre `FilterBoth` com a opção `drop_records`: a lógica exige `stats.num_successes()` pelo menos igual ao fator de replicação, embora nenhum peer receptor grave os registros (`actual.len() == 0`). Isso demonstra a semântica exercitada pelo próprio teste; não foi executado nesta revisão. [Configuração e caso de descarte no teste](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/behaviour/test.rs#L565-L585) · [Sucesso e descarte](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/behaviour/test.rs#L671-L697) · [Verificação de store vazio](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/behaviour/test.rs#L765-L773)

### Publisher alegado local contorna a filtragem

Antes de consultar `record_filtering`, `record_received` verifica se `record.publisher` é igual ao Peer ID local. Se for, não emite `InboundRequest`, não grava e responde ao remetente. O parser de protobuf apenas converte os bytes de `publisher` para um `PeerId` válido; esse campo não prova, por assinatura ou vínculo de transporte, que o valor veio do nó indicado. Assim, um peer conectado pode alegar o Peer ID do receptor e acionar o retorno antecipado, inclusive quando `FilterBoth` está configurado. Esse caminho também produz resposta positiva sem inserir o valor. [Retorno antecipado](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/behaviour.rs#L1831-L1852) · [Parser do publisher](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/protocol.rs#L565-L589)

## Resultado e aplicação ao Ideal Mesh

No modo filtrado, `put_record` bem-sucedido com quorum comprova que peers responderam ao RPC segundo o protocolo; não comprova que a política da aplicação aceitou o conteúdo ou que os peers o persistiram. O teste-fonte demonstra explicitamente essa diferença. Além disso, o campo `publisher` é uma alegação de protocolo e o caminho que declara ser o publisher local escapa à filtragem antes de responder.

Para conteúdo Ideal Mesh que exija autenticidade, autorização ou garantia de armazenamento, validar os bytes e o vínculo entre chave, publisher e assinatura em uma camada própria. Não usar o sucesso de `put_record` como recibo de validação ou persistência. Se o produto exigir essa garantia, definir uma confirmação de aplicação autenticada depois da gravação; `FilterBoth` sozinho não fornece esse protocolo. A matriz permanece N/D e a decisão A00 continua pendente.

## Limites

- Revisão estática de `PUT_VALUE`, filtragem, resposta e contagem de quorum no SHA declarado; não avalia outros comportamentos Kademlia, interoperabilidade nem o desenho de recibos do Ideal Mesh.
- O teste existente foi inspecionado, mas não executado. Sem build, testes, tráfego, fuzzing ou reprodução do caminho de `publisher` alegado.
- Nenhuma dependência ou código do Ideal Mesh foi alterado; sem mudança arquitetural, ADR ou snapshot.
