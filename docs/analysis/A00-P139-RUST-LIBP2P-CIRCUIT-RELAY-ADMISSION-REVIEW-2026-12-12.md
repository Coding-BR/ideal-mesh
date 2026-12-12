# A00 P139 — limites de admissão do Circuit Relay v2 no rust-libp2p

Data: 12/12/2026.

## Objetivo e escopo

Revisar estaticamente o serviço de relay Circuit Relay v2 no rust-libp2p `v0.57.1`, commit `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`. O foco é o limite entre cliente e servidor, anúncio do serviço, cotas de reservas/circuitos e verificações dos limites por peer. A revisão se aplica somente quando a aplicação inclui a feature `relay` e compõe `relay::Behaviour`; o perfil P25 `--no-default-features --features noise,quic` não inclui essa feature. Nenhum build, teste, relay, conexão ou tráfego foi executado.

## Evidências

### O serviço é opcional, mas sua ativação pode ser automática

A feature Cargo `relay` é opcional. `SwarmBuilder::with_relay_client` instala o comportamento/transport do cliente para usar um relay; servir relay exige compor separadamente `relay::Behaviour` no `NetworkBehaviour` da aplicação. [Feature relay](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/libp2p/Cargo.toml#L25-L77) · [Builder do cliente](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/libp2p/src/builder/phase/relay.rs#L40-L94)

Quando a aplicação compõe o comportamento de servidor, `Behaviour::new` começa com anúncio HOP desativado, mas deixa `auto_status_change = true`. Quando o Swarm recebe endereço externo confirmado, o estado muda para `Enable` e o comportamento passa a oferecer o protocolo HOP. A aplicação pode fixar o estado chamando `set_status(Some(Status::Disable))`; `set_status(None)` volta ao modo automático. Isso não habilita o servidor em todo nó: a composição continua explícita. Mas, depois dela, endereço externo pode ativar o anúncio sem uma segunda opção de produto. [Inicialização e status](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/relay/src/behaviour.rs#L254-L343) · [Transição automática](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/relay/src/behaviour.rs#L366-L402) · [Evento de endereço externo](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/relay/src/behaviour.rs#L516-L521)

### Cotas padrão do servidor

`Config::default()` define, por servidor:

| Recurso | Default observado |
|---|---:|
| Reservas simultâneas | 128 no total; 4 por peer |
| Duração de reserva | 1 hora |
| Novas reservas | balde por peer de 30 tokens, um token a cada 2 min; balde por IP de 60 tokens, um token por minuto |
| Circuitos simultâneos | 16 no total; 4 por peer participante |
| Duração de circuito | 2 min |
| Bytes encaminhados | 128 KiB por circuito |
| Novos circuitos | os mesmos limites de taxa por peer e por IP |

O código também limita a 10 os workers inbound e outbound por conexão de relay, com timeout de 60 s para stream. São controles concretos, mas a aplicação ainda precisa escolher se quer oferecer o serviço e se os defaults atendem a seu orçamento operacional. [Defaults](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/relay/src/behaviour.rs#L50-L166) · [Limites do handler](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/relay/src/behaviour/handler.rs#L50-L62) · [Timeouts e workers](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/relay/src/behaviour/handler.rs#L402-L441)

### Desvio nos tetos por peer

No recebimento de reserva nova, o comportamento conta as reservas ativas do peer e recusa somente quando a contagem existente é `>` `max_reservations_per_peer`. Como a comparação ocorre antes de inserir a reserva nova, contagem igual a 4 passa pela condição e permite a quinta reserva. No caminho de circuitos, `num_circuits_of_peer` também é comparado com `>` antes da inserção: com quatro circuitos já associados ao peer, a quinta solicitação pode ser aceita se os outros limites e a reserva do destino permitirem. [Admissão de reserva](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/relay/src/behaviour.rs#L559-L615) · [Admissão de circuito](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/relay/src/behaviour.rs#L684-L730) · [Contagem por peer](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/relay/src/behaviour.rs#L891-L949)

Assim, nesses dois limites, um valor configurado `N` permite `N+1` itens ativos por peer. A cota global de reservas usa `>= max_reservations` e a de circuitos usa `len() >= max_circuits`; portanto, os tetos globais continuam limitando o total. Os baldes de taxa também são controles adicionais e não eliminam a discrepância de uma unidade.

Uma busca estática nos testes do crate encontrou cobertura de recusa com `max_reservations: 0` (cota global), mas não localizou caso de fronteira para `max_reservations_per_peer` ou `max_circuits_per_peer`. Isso descreve a fonte examinada; os testes não foram executados. [Teste de recusa por limite global](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/relay/tests/lib.rs#L365-L420)

## Resultado e aplicação ao Ideal Mesh

O commit tem limites de relay globais, por peer, por IP, de duração e de bytes, e o servidor é um componente opcional. A revisão identificou uma diferença estática de uma unidade nos dois tetos por peer; o efeito fica limitado pelos tetos globais e pelas demais verificações. Não foi confirmada vulnerabilidade nem abuso em execução.

Para o Ideal Mesh, servir relay deve ser uma capacidade explicitamente habilitada pelo operador, sem ativação por mera detecção de endereço externo se a política do produto exigir consentimento. Se esse componente for selecionado, os limites por peer precisam ser tratados como `N+1` no commit revisado até que uma versão corrigida seja validada; derive testes de fronteira para N=0, N e N+1 antes de adotar. O perfil P25 de referência segue sem relay habilitado.

## Limites

- Revisão estática limitada ao servidor Circuit Relay v2 e às fontes no SHA declarado; não cobre operação de relays públicos, seleção de relay pelo cliente, confidencialidade de metadados ou compatibilidade end-to-end.
- O código e os testes existentes foram lidos, não executados. Sem build, tráfego, benchmark, estimativa de custo real ou reprodução das cotas.
- Nenhuma dependência foi adicionada ao Ideal Mesh; sem nota, aprovação, alteração de ADR ou mudança de snapshot. Gate A00 segue PENDENTE.
