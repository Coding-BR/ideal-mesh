# A00 P282 — rechecagem de checks e revisão dos PRs Relay

Data: 14/12/2026. Gate A00 continua PENDENTE; nenhuma nota ou seleção muda.

## Objetivo e método

Atualizar a fotografia P266 dos PRs #6365 e #6849 do rust-libp2p. Consultei refs de `master` e `v0.57.1`, a fonte de admissão no SHA integrado, metadados/compare de cada PR, reviews, check-runs e Actions runs associados aos heads atuais. Apenas leitura de dados públicos; nenhum PR foi alterado, nenhum checkout feito e nenhum teste executado.

## Estado integrado

O `master` continua no SHA `7105dc9163976f9e748880f6b31a1c8e0bd3fa95`; `v0.57.1` continua em `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`. Na fonte de `master`, o limite de reservas por peer ainda compara com `>` e a checagem do total global usa `>=` sem excluir renovação. A correção de `>=` para circuitos continua separada. [Fonte fixada](https://github.com/libp2p/rust-libp2p/blob/7105dc9163976f9e748880f6b31a1c8e0bd3fa95/protocols/relay/src/behaviour.rs#L558-L585).

## Rechecagem dos PRs

| PR | Estado público observado | Check-runs/reviews no head atual | Efeito |
|---|---|---|---|
| [#6365 — limite por peer](https://github.com/libp2p/rust-libp2p/pull/6365) | Aberto, sem merge; head `53eb03c36c0d35ebf217b429dfd402e7afa7a8ed`, atualizado em 01/06/2026; comparação com `master`: 3 commits à frente e 263 atrás ([compare](https://github.com/libp2p/rust-libp2p/compare/7105dc9163976f9e748880f6b31a1c8e0bd3fa95...53eb03c36c0d35ebf217b429dfd402e7afa7a8ed)). | Check-runs listados ([checks](https://github.com/libp2p/rust-libp2p/pull/6365/checks)): `Summary` success, validação de título success e Mergify Merge Queue neutral. A API de Actions lista somente o workflow `Semantic PR` concluído com success ([run](https://github.com/libp2p/rust-libp2p/actions/runs/26782433457)); nenhum run de `cargo test -p libp2p-relay` ou `cargo fmt --check` aparece associado ao head. Reviews seguem `COMMENTED`; `elenaf9` ainda é reviewer solicitado. | Continua como proposta não integrada, antiga e bastante atrás do branch; a conversa de revisão do teste continua sem resolução formal. |
| [#6849 — renovar na cota global](https://github.com/libp2p/rust-libp2p/pull/6849) | Aberto, sem merge; head `059621794deb82f90e6fcba306c10f11c8bf675a`, atualizado em 08/12/2026; comparação com `master`: 2 commits à frente e 7 atrás ([compare](https://github.com/libp2p/rust-libp2p/compare/7105dc9163976f9e748880f6b31a1c8e0bd3fa95...059621794deb82f90e6fcba306c10f11c8bf675a)). | A API de check-runs lista ([checks](https://github.com/libp2p/rust-libp2p/pull/6849/checks)) `Summary` success e Mergify Merge Queue neutral; status combinado permanece `pending`. A API de Actions lista `Continuous integration` e `Interoperability Testing` com `action_required` e `Semantic PR` com `startup_failure` ([CI](https://github.com/libp2p/rust-libp2p/actions/runs/47958206324), [interop](https://github.com/libp2p/rust-libp2p/actions/runs/47958206385), [Semantic PR](https://github.com/libp2p/rust-libp2p/actions/runs/47958205901)). As duas reviews são `COMMENTED`, sem aprovação. Não há job de teste concluído no head consultado. | A fotografia P266 continua válida: workflows de CI/interop não concluíram e Semantic PR falhou ao iniciar. O check-run `Summary success` não substitui esses resultados. A proposta segue não integrada e sem aprovação. |

## Resultado e limites

P266 permanece correto quanto ao que importa para adoção: ambos os PRs continuam abertos e nenhum mudou o `master` ou o release `v0.57.1`; o limite N+1 por peer segue no código integrado. P282 separa duas APIs que dão fotografias distintas: a lista de check-runs mostra resumo/fila, enquanto a API de Actions continua listando para #6849 `action_required` em CI e interop e `startup_failure` em Semantic PR. Para #6365, Actions lista somente Semantic PR success. Nenhum dos heads apresenta job de teste concluído nesta consulta; declarações de teste local nos corpos de PR não foram reproduzidas.

A contagem de commits atrás é pontual e muda com `master`. A API de check-runs não substitui a API de Actions, a revisão do patch nem a execução dos testes. Não fiz checkout, não executei CI, testes ou builds e não validei as correções propostas. Sem mudança de notas, seleção, requisitos, ADRs, snapshots ou arquitetura do Ideal Mesh; matriz N/D e Gate A00 PENDENTE.
