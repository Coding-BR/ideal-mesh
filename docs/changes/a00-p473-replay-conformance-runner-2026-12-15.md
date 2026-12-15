# A00 P473 — ensaio reutilizável dos vetores de replay

- **Objetivo** — executar os vetores P472 por meio de uma interface de estado e detectar as três falhas de conversão descritas em P373.
- **Escopo** — suporte de testes Rust e modelos sintéticos independentes. Nenhum código do candidato é importado ou executado.
- **Riscos** — a simulação de estreitamento para 32 bits não comprova comportamento em ARM32 nem autenticação Noise/FMP.
- **Interfaces** — adaptador de teste para check e accept, com divergências identificadas por caso e etapa.
- **Aceite** — modelo correto passa, cada mutação isolada é detectada pelo vetor correspondente e entradas inválidas são recusadas.
- **Arquitetura** — sem mudança de protocolo ou dependências.
- **Reversão** — remover o ensaio e seus testes e referências.

## Verificação

A formatação passou. A suíte Linux offline passou com 78 testes e quatro ignorados. O bitmap sintético sem mutações correspondeu aos vetores. Cada uma das três mutações de estreitamento gerou divergência no caso previsto. Entradas inválidas foram recusadas antes da criação dos adaptadores.

[Formato e limites](../analysis/A00-P473-REPLAY-CONFORMANCE-2026-12-15.md). Nenhum candidato foi executado.
