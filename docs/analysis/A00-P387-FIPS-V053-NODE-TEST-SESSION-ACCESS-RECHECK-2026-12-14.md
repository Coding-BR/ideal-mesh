# A00 P387 — acesso à sessão Noise pela fixture Node FIPS v0.5.3

Data: 14/12/2026. Rechecagem estática do seam de teste proposto em P386; source FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`. Nenhum teste, build ou patch de candidato foi executado.

## Resultado

A fixture `peer_behind_the_encrypt_workers` devolve um `Node` mutável e `NodeAddr` do peer promovido. O teste pode chegar à sessão existente com `node.get_peer_mut(&node_addr)?.noise_session_mut()`. Ambos os acessores já existem no pin; a fixture não precisa de novo accessor no Node ou em `ActivePeer`. [Fixture UDP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/connected_udp.rs#L300-L348) · [acesso mutável no Node](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/mod.rs#L3115-L3122) · [acesso mutável na sessão do peer](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/peer/active.rs#L581-L589).

`NoiseSession.send_cipher` é privado ao módulo `noise::session`, mas pode ser alterado por método dentro desse módulo. O campo `CipherState.nonce` está visível ao escopo do crate (`pub(super)` em `noise/mod.rs`). Portanto, o seam mínimo continua sendo um método `#[cfg(test)] pub(crate)` em `NoiseSession` que atribui a nonce, chamado pela fixture Node acima. Nenhuma API de produção precisa mudar. [Campos da sessão](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/session.rs#L18-L41) · [campo nonce do CipherState](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/mod.rs#L199-L210).

## Consequência para P386

P386 permanece viável com uma única seam de teste. A sequência `MAX-1` válido → `MAX` recusado pode semear o peer retornado pela fixture, sem construtor de sessão alternativo, acesso direto aos campos de `Node` ou setter em `ActivePeer`. Isso apenas confirma a alcançabilidade estática do seam; não prova compilação nem comportamento em runtime. O teste integrado continua pendente de revisão e aceite da bancada P35. [Desenho P386](A00-P386-FIPS-V053-NODE-TX-NONCE-OVERFLOW-INTEGRATION-DESIGN-2026-12-14.md).

## Limites

Sem mudança de candidato, nota, seleção ou estado dos gates. P292-FIP-03, Gate A00 e P35 continuam pendentes. Nenhum teste ou build executado.
