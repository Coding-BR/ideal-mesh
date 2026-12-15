# A00 P410 — slot transitório do limiter e pending de protocolo no FMP v0.5.3

Data: 15/12/2026. Revisão estática do pin FIPS v0.5.3 `f4a5b4a8e61e340e6be7551608109a5c399f8353`, motivada pela leitura conjunta do traço P399, do observador P405 e do dispatcher P403. Nenhum código candidato foi alterado ou executado.

## Objetivo, escopo e aceite

**Objetivo:** remover a ambiguidade da palavra `pending` no P292-FIP-02: distinguir o slot temporário de handler contado pelo limiter do estado de rekey responder mantido no `ActivePeer`.

**Escopo:** `HandshakeRateLimiter`, `handle_msg1`, `PendingHandshake`, `ActivePeer::answer_rekey`, o teste unitário de duração do slot e o processamento serial de pacotes do harness. Aplicar a distinção documentalmente ao cenário T0–T4 do P399.

**Riscos:** interpretar `pending_count() == 0` após o handler como ausência da sessão de rekey retida; ou interpretar `PendingLimit=0` numa fixture serial como prova de proteção concorrente. Ambos podem gerar cobertura alegada que o cenário não oferece.

**Interfaces afetadas:** somente critérios e registros de auditoria. Nenhuma API, configuração do produto, dependência, ADR, snapshot ou arquitetura muda.

**Aceite:** registrar qual estado cada observação mede; manter as métricas do limiter separadas das asserções de recuperação de msg2; marcar a cobertura de concorrência como não exercitada por P399.

## Evidência do source pinado

`HandshakeRateLimiter::start_handshake` verifica `pending >= max_pending` antes de adquirir o token do bucket e, se admitido, incrementa a contagem e retorna `PendingHandshake`. O `Drop` desse guard decrementa a contagem. Em `handle_msg1`, a variável local nomeada `_slot` mantém o guard durante o handler assíncrono e o libera quando a função retorna; o witness `#[cfg(test)]` confirma que o slot ainda está ocupado dentro do handler. O teste `msg1_handler_holds_its_pending_slot_while_the_handler_runs` verifica que, após os caminhos exercitados terminarem, a contagem voltou a zero.

Isso mede **handlers Msg1 em voo**, não sessões de rekey. A outra pending fica no `ActivePeer`: `answer_rekey` instala a sessão Noise, índices, papel e horário da pending, além de armar a resposta; ela só sai com autenticação de frame na nova época ou expiração/retirada do hold. Portanto o guard do limiter pode ser liberado no retorno de T0 enquanto a sessão responder e seu msg2 seguem retidos até T3. [Guard e limiter](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/rate_limit.rs#L284-L296) · [decisão `PendingLimit`/admissão](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/rate_limit.rs#L382-L410) · [guard em `handle_msg1`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/handshake.rs#L584-L635) · [teste da duração do slot](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/unit.rs#L3015-L3065) · [pending responder do `ActivePeer`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/peer/active.rs#L1248-L1337).

No harness P403, `process_available_packets` captura o tamanho inicial das filas e chama `handle_msg1(packet).await` sequencialmente. Assim, no traço manual T0–T4 só um handler é processado por vez. Configure e registre `max_pending_inbound=1000` (default do pin v0.5.3) para evitar que o cap masque o resultado; como os handlers são seriais, o total de pacotes não equivale à concorrência. Essa sequência espera `PendingLimit=0`, mas isso não exercita saturação concorrente. [Dispatcher do harness](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/spanning_tree.rs#L339-L380) · [default do cap](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/node.rs#L25-L70) · [P403](A00-P403-FIPS-V053-MULTIPEER-HARNESS-MANUAL-TICK-CONTROL-2026-12-15.md).

## Correção do critério P292-FIP-02

Manter separados três grupos de observações:

1. **Decisão de admissão:** os deltas por pacote do observador P405 (`admitted`, `RateLimit`, `PendingLimit`) continuam sendo coletados no `start_handshake`. No P399, espera-se `admitted=4`, `RateLimit=2`, `PendingLimit=0`; registrar explicitamente o valor de `max_pending_inbound` usado.
2. **Slot transitório:** depois de cada handler aguardado, `pending_count()` deve voltar ao baseline. Uma leitura dentro do handler (witness existente ou futuro equivalente) é necessária para provar que o guard ficou retido enquanto o handler executava. A leitura após o retorno, sozinha, prova somente a liberação.
3. **Estado de rekey:** verificar separadamente que a pending responder de A continua presente de T0 até T3, e que o msg2 reenviado é idêntico ao retido em T0; concluir o cutover e limpar a pending conforme o critério de protocolo do P399. `pending_count()` não é proxy dessa sessão.

Uma prova específica de `PendingLimit` sob handlers concorrentes seria um caso separado, com sobreposição real de chamadas e capacidade controlada. Não a inferir desta fixture serial. Também não alterar a ordem esperada: o teste integrado ainda precisa demonstrar recuperação multi-peer, refill e progresso autenticado conforme P292-FIP-02.

## Limites

Esta revisão esclarece a interpretação dos observáveis e refina o roteiro; não implementa o observador/seam, não executa fixture, teste, build, benchmark ou tráfego, e não prova comportamento concorrente em runtime. P292-FIP-02, P35 e Gate A00 continuam pendentes. Sem mudança de notas, seleção, dependências, ADR, arquitetura ou snapshot. [P292](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md) · [P399](A00-P399-FIPS-V053-FMP-RETRY-SPACING-TRACE-2026-12-15.md) · [P405](A00-P405-FIPS-V053-FMP-LIMITER-TEST-OBSERVER-PLACEMENT-2026-12-15.md) · [P407](A00-P407-FIPS-V053-FMP-RETRY-DRIVER-TIMING-RECHECK-2026-12-15.md).
