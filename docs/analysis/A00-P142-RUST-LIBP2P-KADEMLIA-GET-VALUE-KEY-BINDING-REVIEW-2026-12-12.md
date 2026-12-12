# A00 P142 — vínculo da chave em respostas GET_VALUE no Kademlia

Data: 12/12/2026.

## Objetivo e escopo

Revisar estaticamente a validação de `Record` recebido em respostas `GET_VALUE` do rust-libp2p `v0.57.1`, commit `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`. O recorte verifica se a chave do registro retornado é comparada com a chave da consulta antes de emitir `GetRecordOk::FoundRecord`. Não cobre validação específica do conteúdo de cada aplicação.

## Evidências

### O parser preserva a chave recebida sem associá-la à consulta

Para uma resposta `GetValue`, `proto_to_resp_msg` converte o campo protobuf `record` por `record_from_proto` e o inclui em `KadResponseMsg::GetValue`. `record_from_proto` copia `record.key` para o `Record`; nesse caminho não existe chave solicitada para comparação. [Conversão da resposta](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/protocol.rs#L493-L516) · [Conversão do registro](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/protocol.rs#L565-L589)

### O handler emite o registro sem comparar a chave retornada

Ao receber `HandlerEvent::GetRecordRes`, o comportamento encontra `QueryInfo::GetRecord`, mas, se `record` existe, define `found_a_record`, envolve o valor em `PeerRecord` e emite `GetRecordOk::FoundRecord`. O bloco não compara `record.key` com `key` da consulta. Um peer consultado pela chave A pode, portanto, responder com um `Record` cuja chave é B e fazê-lo chegar à aplicação como resultado encontrado da consulta A. [Tratamento da resposta](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/behaviour.rs#L2461-L2508)

`get_record` envia a chave para a busca e pode incluir registros locais; respostas remotas entram pelo fluxo acima. A filtragem `StoreInserts::FilterBoth` rege inserções de registros recebidos para armazenamento e não valida as respostas consumidas por `get_record`. [API `get_record`](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/behaviour.rs#L797-L849) · [Escopo da filtragem](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/behaviour.rs#L157-L172)

### Cobertura-fonte observada

Os testes `get_record` e `get_record_many` consultam uma chave e verificam respostas cujo `Record` é o registro criado para aquela mesma chave. Não encontrei nesses testes uma resposta adversarial cujo `Record.key` difira da chave consultada. Os arquivos foram lidos, não executados. [Teste de consulta](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/behaviour/test.rs#L822-L863) · [Teste com múltiplos resultados](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/behaviour/test.rs#L885-L923)

## Resultado e aplicação ao Ideal Mesh

No SHA revisado, a API pode entregar `FoundRecord` com uma chave diferente da chave consultada. Isso não prova exploração nem escrita no store local: a aplicação recebe o `Record` completo, incluindo `record.key`, e ainda pode rejeitá-lo. O risco é condicional a consumidores que assumam que o resultado corresponde à consulta e usem o valor sem conferir a chave ou validar assinatura e autorização do conteúdo.

No Ideal Mesh, conferir `record.key == requested_key` antes de aceitar ou encaminhar um resultado e validar as provas criptográficas do payload conforme o tipo de dado. Não tratar `FoundRecord` como evidência de autenticidade. A matriz continua N/D e a decisão A00 pendente.

## Limites

- Revisão estática da conversão e entrega de respostas `GET_VALUE` no SHA declarado; sem análise de outros comportamentos de consulta, selector por aplicação ou semântica de assinatura do payload.
- Testes existentes foram lidos, mas não executados. Sem build, teste negativo, tráfego, fuzzing ou reprodução.
- Nenhum código/dependência Ideal Mesh foi alterado; sem mudança de arquitetura, ADR ou snapshot.
