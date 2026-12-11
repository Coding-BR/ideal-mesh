# A00 — registro documental: identidade de serviço e autorização

Data: 11/12/2026

## Escopo

Complementar P14/P15 com rastreamento de alias de peer e grants de aplicação nos caminhos selecionados de FIPS, Freenet core e rust-libp2p, relacionados ao ADR-0002 e ao mínimo privilégio de SECURITY.md.

## Evidência registrada

- FIPS mapeia hostname/alias local para npub; sua ACL resolve o alias e autoriza o peer, com decisão padrão allow sem regra. Os caminhos lidos não mostram identidade de serviço assinada ou política por operação.
- Freenet inclui grant nativo aprovado pelo usuário e vinculado a um contrato/app. O token é persistido como hash e o usuário pode revogá-lo, fechando conexões ativas. O fluxo é limitado à API local/loopback; não é identidade genérica da malha.
- O hosted user context é separado do app grant. A política de operação, os registros Mesh Names e a portabilidade do grant permanecem N/D.
- rust-libp2p request-response fornece PeerId, conexão, codec/protocolos e eventos; o consumidor define autorização e identidade de serviço.
- Testes upstream relevantes foram lidos, mas não executados. Sem nota ou adoção.

## Impacto

Somente documentação e índices A00. Nenhuma regra normativa, snapshot, dependência, API ou código foi alterado. A matriz continua N/D; nenhum candidato foi selecionado.

## Verificações

Leitura estática de fontes e testes nos SHAs P0/P14 e conferência de whitespace documental. Builds, testes, benchmarks, rede e revisão humana não executados.

## Risco e reversão

P16 amplia a evidência de autorização por aplicação do Freenet e separa esse recurso dos requisitos de identidade de serviço do Ideal Mesh. Reverter o commit remove apenas os registros e índices documentais.
