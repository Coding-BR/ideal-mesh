# A00 P492 — ensaio autenticado de sessão FIPS

- **Objetivo** — preparar a regressão autenticada de replay P292-FIP-01.
- **Escopo** — fixture Rust para a árvore de testes do pin FIPS. Validação local por substituto sintético.
- **Riscos** — a API privada e a montagem no checkout exigem verificação com o candidato na bancada autorizada. O caminho do worker FMP permanece separado.
- **Interfaces** — teste de sessão pós-handshake, com e sem AAD, sem mudanças de produção.
- **Aceite** — verificar recusa de tag inválida sem avanço, aceitação de counters válidos e rejeição de replay antigo.
- **Arquitetura** — sem mudança. A00 e P35 seguem pendentes.
- **Reversão** — remover fixture e teste local.

**Verificação** — formatação, Clippy estrito e testes do workspace passaram em Linux x86_64. Os dois testes passaram com o substituto por referências em memória. O candidato e seu código criptográfico não foram executados. A montagem e a execução no pin continuam pendentes de P35.
