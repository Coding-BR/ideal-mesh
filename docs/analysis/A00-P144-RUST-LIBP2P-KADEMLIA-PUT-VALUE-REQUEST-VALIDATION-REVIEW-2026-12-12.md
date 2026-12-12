# A00 P144 — validação do pedido PUT_VALUE no Kademlia

Data: 12/12/2026.

## Objetivo e escopo

Revisar estaticamente o parsing de pedidos `PUT_VALUE` no rust-libp2p `v0.57.1`, commit `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`. O recorte verifica presença do campo `record` e consistência entre a chave externa da mensagem e `Record.key`. Não avalia políticas de autorização específicas do consumidor.

## Evidências

### O parser aceita pedido sem o campo `record`

O encoder da própria biblioteca preenche `message.key` com `record.key` e envia `record: Some(record_to_proto(record))`. No sentido inverso, o ramo de requisição converte `message.record.unwrap_or_default()`; se o campo estiver ausente, cria um `Record` protobuf vazio e o parser retorna `KadRequestMsg::PutValue`. `record_from_proto` converte os campos vazios sem rejeitar a chave nem o valor vazios. O parser de respostas `PUT_VALUE`, em contraste, exige `record` e retorna erro quando falta. [Codificação do pedido](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/protocol.rs#L390-L402) · [Parsing de requisição](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/protocol.rs#L451-L466) · [Parsing estrito da resposta](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/protocol.rs#L547-L557) · [Conversão do registro](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/protocol.rs#L565-L589)

### A chave externa não é comparada à chave do registro

O protobuf descreve `message.key` como a chave associada à mensagem e `Record.key` como a chave do registro. O encoder gera ambas a partir do mesmo `record.key`, mas o parser de requisição ignora `message.key` e constrói o objeto apenas com o `Record` aninhado. Um pedido com campos divergentes é aceito e segue sob a chave interna do `Record`. [Campos protobuf](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/generated/dht.pb.rs#L1-L43) · [Codificação/parsing](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/protocol.rs#L390-L466)

### Caminho até armazenamento e cobertura-fonte

O handler entrega o `Record` decodificado ao comportamento; `record_received` usa `record.key`. A configuração padrão do comportamento é `StoreInserts::Unfiltered`. Com `MemoryStore` e capacidade disponível, o registro vazio passa pela checagem padrão de tamanho: o limite default é 65 KiB, e `put` só rejeita valor cujo tamanho seja maior ou igual a esse teto; a chave vazia é inserida como uma chave normal do mapa. Logo, a ausência de `record` pode ocupar uma entrada para chave e valor vazios. Isso não acrescenta uma capacidade de escrita que um `PUT_VALUE` bem formado já não tenha; é evidência de que o pedido malformado não é recusado. [Entrega pelo handler](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/handler.rs#L928-L944) · [Defaults de filtragem](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/behaviour.rs#L219-L234) · [Uso da chave recebida](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/behaviour.rs#L1831-L1895) · [Cotas default e inserção do MemoryStore](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/record/store/memory.rs#L40-L125)

Os testes de `protocol.rs` exercitam conversão de peers/endereço, não pedidos `PUT_VALUE` ausentes ou com chaves divergentes. Não encontrei caso negativo para essas condições. A fonte foi lida, não executada. [Testes de protocolo](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/kad/src/protocol.rs#L612-L680)

## Resultado e aplicação ao Ideal Mesh

No SHA revisado, o decoder é permissivo para `PUT_VALUE` sem `record` e não verifica igualdade entre `message.key` e `Record.key`. O efeito observado limita-se à aceitação/normalização da entrada: no caminho padrão com `MemoryStore`, um campo ausente pode resultar em um registro vazio caso haja capacidade. Não foi demonstrado bypass de autorização, aumento de poder do remetente, impacto em uma implantação ou efeito no runtime Ideal Mesh. O repositório Ideal Mesh ainda não inclui dependência ou núcleo de rede libp2p; esta evidência pertence à avaliação do candidato-baseline.

Se rust-libp2p for considerado para adoção, exigir `record` e rejeitar chaves divergentes no limite do protocolo; incluir testes negativos para ambos os casos. Manter validação de conteúdo e autorização no consumidor, pois a verificação de envelope não autentica o valor.

## Limites

- Revisão estática do parser e caminho padrão de armazenamento no SHA declarado; sem build, testes, tráfego ou reprodução.
- O efeito de entrada ausente depende do store/configuração ativos e da capacidade disponível; `FilterBoth` permite que a aplicação rejeite o registro.
- Nenhum código/dependência Ideal Mesh foi alterado; sem mudança de arquitetura, ADR ou snapshot. Matriz N/D e gate A00 permanecem pendentes.
