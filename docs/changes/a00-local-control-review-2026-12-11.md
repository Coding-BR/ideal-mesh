# A00 — registro documental: IPC e API local

Data: 11/12/2026

## Escopo

Rastrear a superfície de administração/API local e as fronteiras de acesso em FIPS, Freenet core e rust-libp2p, como continuação dos requisitos de IPC autenticado e autorizado.

## Evidência registrada

- FIPS control socket é habilitado por padrão e inclui comandos mutáveis. Unix aplica acesso por grupo fips/permissões 0770; Windows restringe a 127.0.0.1, mas o código observa que qualquer usuário local pode conectar.
- A API nativa FIPS é distinta e desligada por padrão; a configuração afirma que processos com acesso ao socket podem transmitir sob identidade do nó.
- Freenet client API usa loopback por padrão e fonte/IP para binds mais largos. Hosted mode é opt-in, separa namespace com userToken e rejeita o token se a conexão não provar o salto TLS do proxy local; sem hosted mode, conexões estão no contexto single-user.
- rust-libp2p não inclui API administrativa de daemon. UDS é transporte P2P e não política de usuários locais.
- Capabilities por operação, identidade de serviço, todo o mapa de grants/tokens e revogação continuam N/D.

## Impacto

Somente documentação e índices A00. Nenhum requisito, snapshot, dependência, API ou código foi alterado. Sem notas ou aprovação de candidato.

## Verificações

Leitura estática nos SHAs P0 e conferência de whitespace documental. Builds, testes, rede e validação em SOs não executados.

## Risco e reversão

P15 descreve fronteiras e dependências de configuração; não altera superfícies de rede. Reverter o commit remove o registro documental e os índices sem efeito arquitetural.