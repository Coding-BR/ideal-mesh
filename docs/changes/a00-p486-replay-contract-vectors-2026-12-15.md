# A00 P486 — vetores de replay com precondições da API

- **Objetivo** — fornecer uma fixture P292-FIP-01 que respeite a sequência check, autenticação e accept do pin FIPS.
- **Escopo** — vetores e ensaio Rust sintéticos. A versão 1 permanece histórica e inclui chamadas diretas fora do fluxo normal.
- **Risco** — a versão 1 pode chamar accept com contador fora da janela ou com u64::MAX. O pin não protege accept contra todos esses valores.
- **Interfaces** — fixture versão 2 e validação das precondições antes de criar adaptadores. A execução autenticada Noise/FMP continua separada.
- **Aceite** — rejeitar operações sem check positivo anterior, detectar os dois estreitamentos relevantes ao fluxo válido e cobrir o limite u64 sem aceitar o valor reservado.
- **Reversão** — remover a versão 2 e sua extensão do ensaio. A versão 1 permanece disponível como modelo sintético.
- **Arquitetura** — sem mudança de arquitetura. Nenhum candidato será executado nesta alteração.
- **Verificação local** — formatação, Clippy estrito e testes do workspace passaram em Linux. Os testes detectaram as duas mutações de estreitamento e recusaram entradas inválidas antes de criar o adaptador.
