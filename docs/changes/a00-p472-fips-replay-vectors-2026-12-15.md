# A00 P472 — vetores de estado para P292-FIP-01

- **Objetivo** — fornecer entradas e resultados esperados portáveis para a janela de replay de 2048 posições do pin FIPS.
- **Escopo** — modelo de referência independente em Rust e vetores JSON determinísticos. Nenhum código do candidato ou algoritmo criptográfico é incorporado.
- **Riscos** — o modelo cobre estado de janela, inclusive chamadas diretas fora do fluxo normal. Não comprova autenticação, comportamento do candidato ou execução ARM32.
- **Interfaces** — fixture de teste com contadores decimais em texto para preservar todos os bits de `u64`.
- **Aceite** — cobrir bordas, duplicatas, saltos de 32 bits, chamadas antigas e limite de `u64`, conferir a geração e testar o modelo com resultados explícitos.
- **Arquitetura** — sem mudança do protocolo ou das dependências.
- **Reversão** — remover a fixture e seus testes e referências.

## Verificação

O gerador foi compilado e executado com Rust 1.100.1 em Linux para produzir o JSON. A formatação passou. A suíte offline do workspace passou com 75 testes e quatro ignorados. Os testes conferem resultados explícitos, a igualdade do JSON gerado e a representação dos contadores. Nenhum candidato foi executado.

[Análise e instruções de uso](../analysis/A00-P472-FIPS-REPLAY-STATE-VECTORS-2026-12-15.md).
