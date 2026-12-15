# Registro de mudança — acesso à sessão de teste Node FIPS (P387)

- **Data:** 14/12/2026.
- **Objetivo:** confirmar o caminho mínimo de acesso ao counter TX do peer dentro da fixture Node/UDP de P386.
- **Escopo:** source FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; helper `peer_behind_the_encrypt_workers`, `Node::get_peer_mut`, `ActivePeer::noise_session_mut` e privacidade de `NoiseSession`/`CipherState`.
- **Resultado:** os acessores existentes permitem chegar à sessão Noise do peer. Um método `#[cfg(test)] pub(crate)` em `NoiseSession` basta para semear a nonce; não é necessário novo accessor de Node/peer ou construtor de sessão alternativo.
- **Limites:** inspeção estática; não compilou nem executou o teste proposto. Nenhum arquivo do candidato foi alterado. P292-FIP-03, Gate A00 e P35 continuam pendentes.
- **Verificação:** checkout local corresponde ao SHA fixado; leitura dos acessores e campos no source. Nenhum teste/build executado.
