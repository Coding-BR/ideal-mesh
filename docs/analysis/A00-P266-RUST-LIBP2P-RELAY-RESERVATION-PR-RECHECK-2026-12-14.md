# A00 P266 — recheck das propostas de limite de reservas do rust-libp2p

Data: 14/12/2026. O desvio de limite por peer continua no `master`; há uma proposta aberta com teste de regressão, não integrada. Um segundo limite global durante renovações tem proposta separada. Nenhuma das duas propostas foi promovida a release. Gate A00 permanece PENDENTE.

## Objetivo, escopo e método

Atualizar P213/P214 com o estado público das propostas upstream para as cotas de Circuit Relay v2. Em 14/12/2026, `git ls-remote` confirmou `master` em `7105dc9163976f9e748880f6b31a1c8e0bd3fa95` e `v0.57.1` em `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`. Consultei a fonte no commit atual, os PRs #6365 e #6849, seus diffs, comentários e checks públicos. A consulta é estática; não fiz checkout nem executei os candidatos ou os testes dos PRs.

## Fonte atualmente integrada

No `master` `7105dc9`, a admissão de reserva nova conta as reservas ativas do mesmo PeerId e rejeita somente quando a contagem é `>` `max_reservations_per_peer`; com limite 4, o pedido que encontra 4 ativas ainda passa, permitindo uma quinta. A checagem global imediatamente abaixo rejeita quando o total já é `>= max_reservations`; ela não exclui renovações. O mesmo arquivo já usa `>=` no limite de circuitos por peer. ([admissão de reservas e limite global no SHA atual](https://github.com/libp2p/rust-libp2p/blob/7105dc9163976f9e748880f6b31a1c8e0bd3fa95/protocols/relay/src/behaviour.rs#L558-L579), [admissão de circuitos](https://github.com/libp2p/rust-libp2p/blob/7105dc9163976f9e748880f6b31a1c8e0bd3fa95/protocols/relay/src/behaviour.rs#L691-L700).)

## PR #6365 — limite por peer

O [PR #6365](https://github.com/libp2p/rust-libp2p/pull/6365) propõe trocar `>` por `>=` e acrescenta `enforce_reservation_limit_per_peer_across_connections`, usando duas conexões/instâncias com o mesmo PeerId. Em 14/12, o PR continuava aberto, sem merge. Seu head era `53eb03c36c0d35ebf217b429dfd402e7afa7a8ed`; comparado ao `master` atual, a API pública reporta três commits à frente e 263 atrás. O único workflow visível para esse head era `Semantic PR`; não apareceu execução do `cargo test -p libp2p-relay` ou `cargo fmt --check` no CI consultado. ([diff do PR](https://github.com/libp2p/rust-libp2p/pull/6365/files), [run visível](https://github.com/libp2p/rust-libp2p/actions/runs/26782433457).)

Há comentários de revisão agradecendo a regressão e sugerindo simplificar o cenário para um cliente com dois endereços do relay. O autor questiona se isso garante duas conexões simultâneas com o mesmo PeerId e mantém a justificativa para o cenário proposto. Os estados de revisão são `COMMENTED`; não são aprovação formal. A discussão não prova que o teste falha, mas mantém em aberto o formato da cobertura. ([conversa e revisão](https://github.com/libp2p/rust-libp2p/pull/6365#discussion_r3143138566).)

## PR #6849 — renovação quando a cota global está cheia

O [PR #6849](https://github.com/libp2p/rust-libp2p/pull/6849) propõe uma correção separada: aplicar `!renewed` também à checagem `max_reservations`, para que uma renovação preserve a reserva já ocupada enquanto uma reserva nova continue sendo rejeitada no teto. Seu teste proposto cobre uma reserva global igual a 1, uma renovação do cliente existente e a rejeição de um segundo cliente. A origem deste limite é o código atual descrito acima; não é o mesmo off-by-one per-peer do #6365. ([diff do PR](https://github.com/libp2p/rust-libp2p/pull/6849/files).)

Em 14/12, #6849 permanecia aberto e sem merge, com head `059621794deb82f90e6fcba306c10f11c8bf675a`, dois commits à frente e sete atrás do `master` consultado. O autor declara no corpo do PR que a regressão falhou antes da correção e que `cargo test`, Clippy e rustfmt passaram localmente. Os runs públicos ligados ao head mostram `action_required` em Continuous Integration e Interoperability Testing, e `startup_failure` em Semantic PR; portanto, esses resultados declarados não foram confirmados pelos workflows públicos consultados. ([CI](https://github.com/libp2p/rust-libp2p/actions/runs/47958206324), [interop](https://github.com/libp2p/rust-libp2p/actions/runs/47958206385), [detalhes e declaração de teste](https://github.com/libp2p/rust-libp2p/pull/6849).)

## Efeito em P213/P214 e limites

P213 permanece correto ao afirmar que o limite per-peer ainda usa `>` no branch auditado e que o release `v0.57.1` permite N+1. P266 acrescenta que existe uma proposta e um teste-fonte em um PR separado, mas esse material não está integrado ao branch nem ao release. O teste proposto não deve ser descrito como executado pelo CI; a checagem pública do head não mostra esse job. P214 continua sendo o resultado de CI do SHA `7105dc9` consultado na época e não foi reinterpretado como validação do PR #6365.

O comportamento de renovação no teto global é um achado distinto do limite por peer e permanece no `master` atual. #6849 contém uma regressão e relata execução local, mas as execuções de CI públicas consultadas não concluíram os workflows de teste. Não inferir a presença de qualquer correção em release a partir desses PRs abertos.

Sem mudança em notas, seleção, dependências, ADRs, snapshots ou arquitetura do Ideal Mesh. Nenhum teste ou build foi executado nesta auditoria. A matriz continua N/D; Gate A00 permanece PENDENTE.

## Complemento P267 — rate limiter durante renovações

P267 confirma que o diff #6849 contorna somente a checagem do teto global para `renewed`; o fluxo continua chamando os rate limiters. O teste proposto usa `Config::default()` e não verifica renovação com bucket customizado esgotado. Isso delimita o escopo da proposta, sem concluir que a política de frequência seja defeituosa. [Análise estática P267](A00-P267-RUST-LIBP2P-RELAY-RENEWAL-RATE-LIMITER-SCOPE-2026-12-14.md).
