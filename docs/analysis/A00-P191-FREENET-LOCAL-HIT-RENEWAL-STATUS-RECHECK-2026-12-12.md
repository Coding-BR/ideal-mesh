# A00 P191 — rechecagem da PR Freenet #6789 após CI e atualização da simulação

Data: 12/12/2026 (America/Sao_Paulo). Revisão estática e de evidência pública; nenhuma execução local.

## Objetivo e escopo

Atualizar o estado da PR #6789 após a revisão P186, comparar seu head com a `main` atual e registrar o resultado do CI e das novas informações sobre a simulação de entrega de UPDATE.

**Pins observados:** `main` em `825ee447e15542ae51708069682b24802a01a0cb`; branch da PR em `346277e82e4cd5695d2d6b2d787e18c72ee6c8d6`. O head da PR continua igual ao de P186; a `main` avançou. Nenhum código, teste, build ou benchmark foi executado nesta revisão.

## Código e evidência de CI

Na `main` atual, `register_host` ainda registra o downstream e chama `ring.subscribe(key)` incondicionalmente. No head da PR, a chamada é omitida apenas para hit local (`upstream_peer.is_none()`) com lease ativa (`ring.is_subscribed`) quando `reconcile_wants_renewal` diz que esse host deve renovar. A função consulta um snapshot atual dos sinais de demanda — cliente local, acesso local recente e downstream estritamente mais distante — e retorna verdadeiro quando a localização própria ainda é desconhecida. Para gate falso, forwarded subscribe ou ausência de lease viva, a assinatura continua sendo criada/estendida.

O head contém quatro testes unitários com relógio pausado segundo o diff e a revisão upstream: lease ativa e janela de renovação, ausência de lease, gate que recusa renovação e controle do caminho encaminhado. A execução CI `48710388121`, associada ao commit `346277e`, terminou **Success** em 11/12; a página lista Unit & Integration, Simulation, Fmt, Clippy, Windows e macOS. Isso confirma os jobs daquela execução, não a entrega de UPDATE no cenário de campo.

## Gate de simulação e limites ainda abertos

A PR continua aberta e a discussão informa que foi adiada para depois do patch freeze de 13/12. A comparação pré-merge ainda exigida — mesmo sweep com gateway em 30 conexões, peers em 5, com e sem a mudança, demonstrando subscriber que perde UPDATE em `main` e recebe com a PR — não aparece como concluída. O autor relata que o controle de cap 30 removeu cinco assinantes stale em cada um de dois seeds, mas `unlinked_hosts` ainda conta 1 e 2 em `main`. O sweep diferencial e asserções sobre esse sinal continuam pendentes.

O registro de revisão da própria PR mantém limites relevantes: não há teste ponta a ponta de um PUT perto da chave chegando ao subscriber; o caminho de renovação não garante avanço estrito para mais perto da chave e pode terminar em holder que não renova; e o loop de `freenet-hosted` já tentava dez renovações por tick de 30 s mesmo com mediana relatada de aproximadamente 70 pendentes. A PR estima carga adicional de até 1,7% em hora típica e 9% na mais ocupada, em dados de operação publicados pelo mantenedor, não medidos nesta revisão. O gate local também pode deixar de concordar com o loop após desconexão do downstream ou fim de acesso recente, até um novo hit local reinstalar a lease.

O CI verde e os testes unitários reduzem incerteza sobre o guard e seus ramos imediatos, mas não atendem o gate funcional de entrega do update nem resolvem a capacidade do scheduler. A revisão upstream diz ainda que o terceiro commit `346277e`, a simplificação atual do guard, não recebeu uma rodada própria de revisão de código.

## Resultado para o Gate A00

A correção mantém uma hipótese de mecanismo plausível para o issue #6579 e a implementação atual é mais restrita que a primeira proposta: só preserva lease viva quando o gate real de renovação também quer renovar. O workflow CI passou, mas a evidência pública atual mantém a PR adiada e a comparação diferencial sem resultado. Não tratar como correção de entrega validada nem como aprovada para adoção.

Sem mudança de nota, seleção ou adoção. Matriz N/D e Gate A00 PENDENTE. Sem mudança de arquitetura no Ideal Mesh; ADRs e snapshots inalterados.

## Fontes fixadas

- [PR #6789 — descrição, revisões e estado do gate](https://github.com/freenet/freenet-core/pull/6789)
- [Workflow CI da PR, run `48710388121`](https://github.com/freenet/freenet-core/actions/runs/48710388121)
- [Código `subscribe.rs` na main observada `825ee447`](https://github.com/freenet/freenet-core/blob/825ee447e15542ae51708069682b24802a01a0cb/crates/core/src/operations/subscribe.rs#L1237-L1255)
- [Código `subscribe.rs` no head da PR `346277e`](https://github.com/freenet/freenet-core/blob/346277e82e4cd5695d2d6b2d787e18c72ee6c8d6/crates/core/src/operations/subscribe.rs#L1250-L1272)
- [Gate `reconcile_wants_renewal` e construção do snapshot](https://github.com/freenet/freenet-core/blob/346277e82e4cd5695d2d6b2d787e18c72ee6c8d6/crates/core/src/node/op_state_manager.rs#L1505-L1649)
- [Semântica de lease ativa em `Ring::is_subscribed`](https://github.com/freenet/freenet-core/blob/346277e82e4cd5695d2d6b2d787e18c72ee6c8d6/crates/core/src/ring.rs#L4881-L4924)
- [Issue #6808 — correção do setup dos seeds isolados](https://github.com/freenet/freenet-core/issues/6808)
- [Issue #5564 — fila de renovações e capacidade](https://github.com/freenet/freenet-core/issues/5564)
