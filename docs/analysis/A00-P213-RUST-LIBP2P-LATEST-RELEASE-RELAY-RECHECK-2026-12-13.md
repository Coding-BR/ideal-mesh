# A00 P213 — rechecagem do baseline rust-libp2p e dos limites do relay

Data: 13/12/2026.

## Objetivo e escopo

Atualizar a referência do baseline rust-libp2p após P212 e reexaminar P139 e a permanência dos achados P140–P144 ao comparar o tag estável com `master`. A revisão usa o tag `v0.57.1` (`2fed78f074af91e0c7440eedd08b8f898ad4a3fe`) e o ponteiro atual de `master` (`7105dc9163976f9e748880f6b31a1c8e0bd3fa95`). É leitura de Git/fontes e metadados; não executei testes, builds ou tráfego.

## Referência de release

- A página oficial de releases marca `v0.57.1` como `Latest`, publicado no commit `2fed78f`. [Release oficial](https://github.com/libp2p/rust-libp2p/releases/tag/v0.57.1).
- `git ls-remote` confirma `master` em `7105dc9163976f9e748880f6b31a1c8e0bd3fa95` e o tag `v0.57.1` em `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`; não há tag `v0.58.0` no conjunto consultado.
- O `CHANGELOG.md` do `master` já contém seção `0.58.0`, com MSRV `1.89.0` e feature `stream`, mas sem release/tag correspondente. [Changelog atual](https://github.com/libp2p/rust-libp2p/blob/7105dc9163976f9e748880f6b31a1c8e0bd3fa95/libp2p/CHANGELOG.md#L172-L179). Assim, o comparador estável permanece `v0.57.1`; o branch é referência de desenvolvimento, não evidência de que uma correção já foi publicada.

## Rechecagem do Circuit Relay v2 (P139)

- No release estável `v0.57.1`, a admissão de nova reserva rejeita somente quando a contagem existente é `>` `max_reservations_per_peer`, e a admissão de circuito faz o mesmo com `max_circuits_per_peer`. Como ambas são verificadas antes de inserir, os dois limites permitem `N+1` no release auditado. [Fonte do tag](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/protocols/relay/src/behaviour.rs#L559-L720).
- Em `master`, o limite de circuitos foi alterado para `>=`, removendo esse desvio naquele caminho, e foi adicionado um teste-fonte que solicita o circuito seguinte após chegar ao limite. [Código atual](https://github.com/libp2p/rust-libp2p/blob/7105dc9163976f9e748880f6b31a1c8e0bd3fa95/protocols/relay/src/behaviour.rs#L684-L720) · [Teste-fonte](https://github.com/libp2p/rust-libp2p/blob/7105dc9163976f9e748880f6b31a1c8e0bd3fa95/protocols/relay/tests/lib.rs#L759-L839).
- A reserva por peer continua usando `>` em `master`; não localizei teste-fonte de fronteira para `max_reservations_per_peer`. Logo, o caso N+1 permanece no branch atual para reservas. Não executei o novo teste de circuitos; a existência do teste-fonte não comprova resultado de CI.
- A mudança do branch não altera a conclusão aplicável ao release atualmente marcado `Latest`: os dois tetos têm o desvio no `v0.57.1`. A correção de circuitos em `master` ainda não deve ser tratada como correção distribuída em release.

## Permanência dos achados Kademlia P140–P144

A comparação de arquivos entre `v0.57.1` e o `master` consultado não mostra alterações nas fontes de lógica examinadas em P140–P144: `protocols/kad/src/behaviour.rs`, `protocols/kad/src/protocol.rs`, `protocols/kad/src/record/store/memory.rs` e `protocols/kad/src/jobs.rs`. `handler.rs` e trechos de teste tiveram mudanças de fluxo `Infallible`/logging fora das linhas e semânticas citadas nesses relatórios. Portanto, os achados estáticos permanecem aplicáveis à fonte correspondente em `master`, sob as mesmas condições e limites descritos nos relatórios. Isso não demonstra impacto em uma aplicação Ideal Mesh nem resultado de runtime.

## Resultado e limites

O baseline estável continua fixado em `v0.57.1`. P139 precisa ser lido por versão: ambos os limites por peer permitem N+1 no release estável; no `master`, o limite de circuitos foi corrigido e ganhou teste-fonte, mas o limite de reservas permanece N+1 sem teste de fronteira localizado. P140–P144 não tiveram mudança relevante nas fontes Kademlia examinadas. O branch `master` não foi promovido a versão candidata aprovada; todos os achados e a pontuação da ficha continuam sujeitos ao gate A00.

Sem testes/builds executados, nota, adoção ou mudança arquitetural. Gate A00 continua pendente.

## Recheck P266 — propostas de correção de reservas — 14/12/2026

P266 encontrou o [PR #6365](https://github.com/libp2p/rust-libp2p/pull/6365), aberto e sem merge, que propõe mudar o limite por peer de `>` para `>=` e acrescenta teste de duas conexões com o mesmo PeerId. A conversa de revisão discute se uma estratégia alternativa de teste reproduz as duas conexões; o único workflow público visível para o head era validação semântica do PR, sem execução de teste relay indicada. O `master` `7105dc9` continua com `>` e não contém a regressão proposta. [Recheck completo](A00-P266-RUST-LIBP2P-RELAY-RESERVATION-PR-RECHECK-2026-12-14.md).

P266 também separa o [PR #6849](https://github.com/libp2p/rust-libp2p/pull/6849), que trata de renovar uma reserva existente quando a cota global está cheia. Esse PR relata testes locais, mas permanece aberto; CI e interop aparecem como `action_required`, e Semantic PR como `startup_failure` na consulta pública. Ele não substitui nem corrige, no branch integrado, o achado per-peer P139/P213. Nenhum teste ou build foi executado por esta auditoria.
