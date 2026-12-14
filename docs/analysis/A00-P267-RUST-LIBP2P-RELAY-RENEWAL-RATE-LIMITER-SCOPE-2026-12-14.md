# A00 P267 — escopo dos rate limiters no PR de renovação Relay

Data: 14/12/2026. P267 complementa P266 com leitura estática do efeito da correção proposta em #6849 sobre os limitadores de frequência. A proposta contorna a cota de capacidade global para renovações, mas continua submetendo essas mensagens aos rate limiters configurados. O teste proposto usa limites default; não define a política para limitadores customizados mais estritos. Gate A00 permanece PENDENTE.

## Objetivo e método

Verificar se a correção de #6849 para renovar reservas quando `max_reservations` está cheio também ignora rate limiters de reserva, e qual perfil o teste proposto efetivamente cobre. Li o handler e `Config::default()` em `master` `7105dc9163976f9e748880f6b31a1c8e0bd3fa95`, o algoritmo `GenericRateLimiter`, e o diff público do head `059621794deb82f90e6fcba306c10f11c8bf675a` do PR. Em 14/12/2026, a API pública ainda registrava o PR como aberto, sem merge; os workflows permaneciam `action_required`/`startup_failure`. Nenhum código foi compilado ou executado.

## Encadeamento de configuração e chamada

No handler atual, a checagem de capacidade por peer condiciona-se a `!renewed`; a checagem do total global não o faz. Em seguida, quando as checagens anteriores passam, o fluxo sempre chama `reservation_rate_limiters.iter_mut().all(...)` com o peer e o endereço da conexão, sem condição sobre `renewed`. O diff de #6849 envolve somente o predicado da cota global em `!renewed`; preserva a verificação de rate limiters. ([handler no SHA atual](https://github.com/libp2p/rust-libp2p/blob/7105dc9163976f9e748880f6b31a1c8e0bd3fa95/protocols/relay/src/behaviour.rs#L559-L583), [diff do PR #6849](https://github.com/libp2p/rust-libp2p/pull/6849/files).)

`Config::default()` cria um token bucket por PeerId com capacidade 30 e recarga de um token a cada dois minutos, e outro por IP com capacidade 60 e recarga de um token a cada minuto. `try_next` diminui o saldo e retorna `false` quando não resta token. Assim, no padrão, uma renovação que chega ao rate limiter pode usar tokens disponíveis; numa configuração customizada cujo bucket esteja esgotado, o rate limiter ainda pode rejeitar a renovação com `ResourceLimitExceeded`. Esta é uma regra independente da cota de capacidade global, não evidência de que a correção #6849 seja ineficaz. ([defaults](https://github.com/libp2p/rust-libp2p/blob/7105dc9163976f9e748880f6b31a1c8e0bd3fa95/protocols/relay/src/behaviour.rs#L126-L139), [consumo de token](https://github.com/libp2p/rust-libp2p/blob/7105dc9163976f9e748880f6b31a1c8e0bd3fa95/protocols/relay/src/behaviour/rate_limiter.rs#L102-L120).)

## Cobertura do teste proposto

O teste `reservation_renewal_succeeds_at_max_reservations` configura `max_reservations = 1`, `reservation_duration = 4s` e usa `..relay::Config::default()`. Portanto, a regressão cobre uma renovação sob os token buckets default e também verifica que uma reserva nova do segundo cliente é recusada quando a cota global está cheia. O teste não altera nem esgota os rate limiters, então não estabelece comportamento para um rate limiter customizado com saldo zero durante a renovação. O corpo do PR declara execuções locais de `cargo test`, Clippy e rustfmt; no estado público consultado, Continuous Integration e Interoperability Testing estavam `action_required`, e Semantic PR `startup_failure`, sem confirmação desses testes pelo CI. ([teste e declaração no PR](https://github.com/libp2p/rust-libp2p/pull/6849), [run de CI](https://github.com/libp2p/rust-libp2p/actions/runs/47958206324).)

## Conclusão e limites

O PR #6849 corrige, se integrado, o caso em que a reserva existente é contada contra o teto global durante a renovação. Ele não remove o controle de frequência: uma renovação continua consumindo token depois que as condições de capacidade passam. Isso mantém o rate limit aplicado; a auditoria não determina se Ideal Mesh deve isentar renovações, conceder capacidade própria ou limitar a frequência de forma diferente.

Para o Ideal Mesh, a decisão de política deve separar claramente slot persistente, renovação e rate limit de novas reservas. Se renovações precisarem sobreviver à exaustão do rate limiter de admissão de novas reservas, isso deve ser especificado e coberto por um teste dedicado; não foi demonstrado nem decidido aqui. Sem nota, seleção, dependência, ADR, snapshot, mudança arquitetural ou alteração de código. A00 permanece PENDENTE.
