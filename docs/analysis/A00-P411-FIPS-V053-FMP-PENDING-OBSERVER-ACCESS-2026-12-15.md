# A00 P411 — acesso test-only à pending responder no harness FMP

Data: 15/12/2026. Revisão estática no pin FIPS v0.5.3 `f4a5b4a8e61e340e6be7551608109a5c399f8353`, como continuação de P410. Nenhum código candidato foi alterado ou executado.

## Objetivo, escopo e aceite

**Objetivo:** confirmar se a fixture P292-FIP-02 consegue observar que a sessão de rekey responder de A continua pendente sem adicionar API ou seam.

**Escopo:** acesso Node → ActivePeer, getters da sessão/índices, papel do rekey e usos existentes em testes da crate.

**Riscos:** adicionar um accessor de produção desnecessário; ou usar apenas `pending_count()` para inferir o estado de protocolo, que P410 mostrou medir outro ciclo de vida.

**Interfaces afetadas:** documentação de auditoria apenas. Nenhuma API, código, dependência, ADR, snapshot ou arquitetura muda.

**Aceite:** identificar getters já utilizáveis pela fixture interna e propor observações de identidade da pending em T0/T3 sem alegar execução.

## Caminho de observação existente

`Node::get_peer(&NodeAddr)` retorna `Option<&ActivePeer>` e `ActivePeer::pending_new_session()`, `pending_our_index()` e `pending_their_index()` são públicos. `ActivePeer::pending_role()` e o enum `RekeyRole` são `pub(crate)`, portanto uma fixture dentro da crate pode distinguir `Responder` de `Initiator` sem alterar visibilidade. O próprio `spanning_tree.rs` já usa `get_peer` para inspecionar peers no mesmo tipo de harness.

Assim, no hub, a futura fixture pode capturar após T0 e verificar antes/depois do retry em T3: `pending_role() == Some(RekeyRole::Responder)`, `pending_new_session().is_some()`, e os dois índices iguais ao snapshot inicial. O envio deve ainda comparar byte a byte o msg2 reenviado com a cópia de T0. Depois do primeiro frame autenticado na nova época, esperar a pending ser promovida/limpa segundo o caminho de cutover. Essa combinação identifica o estado do protocolo e confirma sua continuidade; não depende do contador RAII do limiter nem exige novo accessor. [Node::get_peer](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/mod.rs#L3116-L3122) · [getters e papel de ActivePeer](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/peer/active.rs#L1180-L1224) · [RekeyRole crate-private](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/proto/fmp/core.rs#L139-L147) · [uso existente de get_peer no harness](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/spanning_tree.rs#L997-L1004) · [resend byte-idêntico em teste de par](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/establish_chartests.rs#L290-L304).

## Limites

Os acessores tornam a observação implementável dentro da crate, mas não provam que o traço multi-peer foi implementado nem executado. P292-FIP-02 ainda requer combinar esses snapshots com disputa/refill do limiter, recuperação de A e cutover autenticado de A/B/C. P35 e Gate A00 permanecem pendentes. Sem mudança de nota, seleção, dependências, ADR, arquitetura ou snapshot. [P410](A00-P410-FIPS-V053-FMP-LIMITER-VS-PROTOCOL-PENDING-2026-12-15.md) · [P399](A00-P399-FIPS-V053-FMP-RETRY-SPACING-TRACE-2026-12-15.md).
