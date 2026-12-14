# A00 P299 — renovação de reservas Relay no pin rust-libp2p v0.57.1

Data: 14/12/2026. **Leitura estática do commit `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`; nenhum teste, build, relay ou tráfego foi executado.**

## Objetivo e escopo

Fechar a lacuna P292-LIB-02 no pin de release: distinguir o teto global de reservas dos limitadores de frequência durante a renovação. A análise é do `v0.57.1`; resultados de `master` e do PR #6849 são contexto suplementar, não evidência substituta. A aplicação só é afetada se compuser `relay::Behaviour` como servidor.

## Caminho de admissão no pin

Ao receber `ReservationReqReceived`, o comportamento pula o limite por peer quando `renewed` é verdadeiro. A verificação global seguinte não tem essa exceção: ela soma todas as reservas ativas e recusa quando a contagem existente é `>= max_reservations`. Logo, se a cota global estiver exatamente cheia, a renovação de uma reserva já contada é negada com `ResourceLimitExceeded`; ela não é tratada como uma nova vaga. A conclusão decorre da condição e da ordem de avaliação no código, sem reprodução em runtime. [Admissão e resposta](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/relay/src/behaviour.rs#L521-L559)

Se a contagem global ainda estiver abaixo do teto, o fluxo também avalia todos os `reservation_rate_limiters`, sem excluir `renewed`. O rate limiter por peer consome um token ao aceitar a chamada; o limiter por IP faz o mesmo quando o endereço contém um IP. Portanto, uma renovação pode consumir tokens disponíveis e uma customização com bucket esgotado pode recusá-la. Como os limitadores são avaliados em sequência, um bucket anterior pode consumir token mesmo se um posterior recusar a chamada; não há rollback nesse caminho. Se uma condição anterior já negar a reserva, o `||` interrompe a avaliação e os limitadores seguintes não são chamados. [Chamadas aos limitadores](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/relay/src/behaviour.rs#L531-L545) · [Consumo de token](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/relay/src/behaviour/rate_limiter.rs#L94-L112) · [Defaults por peer e IP](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/relay/src/behaviour.rs#L113-L150)

## Cobertura encontrada

A árvore do crate nesse SHA contém um arquivo de integração em `protocols/relay/tests/lib.rs`. O teste `reservation()` cobre uma reserva inicial e uma renovação com a configuração default. `propagate_reservation_error_to_listener()` define `max_reservations: 0` e cobre a recusa de uma reserva inicial. A busca no arquivo não encontrou configuração `max_reservations_per_peer`, bucket de taxa customizado/esgotado, renovação com cota global cheia nem renovação com rate limiter esgotado. O código desses testes foi lido, não executado. [Árvore do crate](https://github.com/libp2p/rust-libp2p/tree/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/relay) · [Reserva e renovação default](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/relay/tests/lib.rs#L38-L80) · [Recusa global em zero](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/relay/tests/lib.rs#L341-L388)

## Resultado para o plano P292

P292-LIB-02 permanece aberto porque a política desejada para a renovação ainda precisa ser definida e testada. O próximo teste deve separar: (1) cota global cheia durante renovação; (2) uma nova reserva quando a cota está cheia; (3) renovação com rate limiter default; (4) renovação com limitador por peer e por IP customizado esgotado e após refill. O caso de rate limit deve ter vaga global para que uma recusa anterior não masque o caminho. Registrar se a renovação deve preservar o slot existente e se deve consumir token antes de declarar aceite.

P267 descreve o comportamento proposto no `master` e no PR #6849 consultados naquela revisão. P299 fixa o comportamento da release consultada e não conclui se ela deve ser corrigida, nem se o PR foi integrado ao pin. [P267 — análise no master/PR](A00-P267-RUST-LIBP2P-RELAY-RENEWAL-RATE-LIMITER-SCOPE-2026-12-14.md) · [P282 — status público dos PRs](A00-P282-RUST-LIBP2P-RELAY-PR-CHECK-RECHECK-2026-12-14.md) · [P292 — plano comparativo](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md)

Nenhum código candidato, dependência, nota, snapshot, ADR ou arquitetura foi alterado. Matriz permanece N/D; Gate A00 continua PENDENTE.
