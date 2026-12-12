# A00 P143 — truncamento de TTL subsegundo no Kademlia

Data: 12/12/2026.

## Objetivo e escopo

Revisar estaticamente a conversão da expiração de `Record` para o campo `ttl` do protocolo Kademlia no rust-libp2p `v0.57.1`, commit `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`. O recorte segue expirações futuras menores que um segundo no encoder e no decoder; não avalia política de negócio dos consumidores.

## Evidências

### TTL restante positivo pode ser serializado como zero

`Record.expires` é um `Option<Instant>` público. `record_to_proto` codifica um prazo futuro como `(t - now).as_secs() as u32`, que trunca a parte fracionária. Se restar entre 1 ns e menos de 1 s, o campo `ttl` recebe `0`. O mesmo encoder é usado para pedidos `PUT_VALUE` e respostas `GET_VALUE`. O campo protobuf documenta a unidade em segundos; o comentário local registra que `0` significa “não expira”. [Campo `Record.expires`](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/record.rs#L82-L108) · [Unidade do TTL protobuf](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/generated/dht.pb.rs#L18-L22) · [Usos do encoder](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/protocol.rs#L390-L437) · [Codificação e comentário sobre zero](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/protocol.rs#L591-L607)

### O decoder interpreta TTL zero como ausência de expiração

`record_from_proto` só define `expires` quando `record.ttl > 0`; para `0`, grava `None`. Assim, o par encoder/decoder transforma um prazo finito subsegundo em um registro sem expiração representada. Em inserções recebidas, o comportamento também combina o prazo remoto com o limite local configurado; se o TTL remoto foi convertido em `None`, a duração resultante depende dessa configuração. Em respostas `GET_VALUE`, a aplicação recebe o `Record` decodificado com `expires: None`. [Decodificação do TTL](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/protocol.rs#L565-L589) · [Política local ao receber `PUT_VALUE`](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/behaviour.rs#L1857-L1889)

### Cobertura-fonte observada

No arquivo `protocol.rs`, não encontrei teste para conversão de `Record.expires` em TTL, limite de um segundo ou round-trip entre encoder e decoder. Os testes desse arquivo cobrem peers/endereço. Há testes de expiração em outras áreas, mas eles não verificam esse limite de serialização. A fonte foi lida, não executada. [Testes de protocolo](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/protocol.rs#L612-L680)

## Resultado e aplicação ao Ideal Mesh

O caminho estático contém uma perda de expiração para prazos positivos menores que um segundo. Um registro com prazo próximo pode ser tratado pelo peer remoto como sem expiração no decoder; no caso de armazenamento, a duração efetiva passa a depender da política local do receptor. A análise não demonstra impacto em uma implantação nem identifica um fluxo Ideal Mesh que use deliberadamente TTL subsegundo.

Para dados Ideal Mesh, evitar expirações subsegundo em registros enviados pela DHT até que o arredondamento ou o formato do TTL seja tratado; verificar `expires` recebido e aplicar também a expiração da aplicação. Uma codificação que arredonde TTL positivo para pelo menos um segundo evitaria o zero especial, com extensão potencial inferior a um segundo; uma unidade mais precisa preservaria melhor os prazos.

## Limites

- Revisão estática do encoder, decoder e recepção de `PUT_VALUE` no SHA declarado; sem execução, tráfego ou reprodução.
- Não foi avaliado se consumidores Ideal Mesh definem expirações subsegundo ou se outros mecanismos de expiração compensam a perda.
- Sem build, testes, fuzzing, alteração de código/dependência, arquitetura, ADR ou snapshot. Matriz N/D e gate A00 permanecem pendentes.
