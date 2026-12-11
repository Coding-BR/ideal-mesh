# A00 — registro documental: autenticação FIPS, Freenet e libp2p

Data: 11/12/2026

## Escopo

Complementar P11–P13 com rastreamento estático de identidade, autenticação de conexão, autorização e persistência de chaves nos commits P0 de FIPS v0.5.3, Freenet core v0.2.176 e rust-libp2p v0.57.1.

## Evidência registrada

- FIPS: Noise IK no FMP vincula identidade à chave estática; autorização de peer ocorre após o handshake e peer não listado recebe decisão padrão allow.
- Freenet: QUIC/TLS 1.3 prova a chave X25519 esperada ou, no ingresso gateway sem chave conhecida, prova posse da chave apresentada pelo cliente. Isso não identifica o operador.
- rust-libp2p: Noise/TLS autenticam o peer e o Swarm compara Peer ID esperado em saída. Plaintext troca Peer ID/chave sem assinatura ou criptografia; o crate o documenta como inseguro e de teste.
- Ciclos de identidade variam; política de serviço, rotação, recuperação, revogação, IPC e E2EE por relay continuam sem prova. P14 liga as afirmações aos arquivos nos SHAs fixados.

## Impacto

Somente documentação e índices de auditoria. Nenhuma regra normativa, snapshot, dependência, código de rede ou API foi alterada. A matriz permanece N/D; nenhum candidato foi selecionado.

## Verificações

Confirmados SHAs e estado limpo dos três checkouts temporários. Revisão estática de arquivos-fonte e conferência de whitespace documental. Builds, testes, benchmarks, rede e testes negativos não executados.

## Risco e reversão

P14 registra limites dos perfis, política de admissão e persistência; não altera upstream nem habilita transportes. Reverter o commit documental remove relatório e índices sem efeito arquitetural.