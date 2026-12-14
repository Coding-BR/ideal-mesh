# A00 P372 — correção do critério P292-FIP-01

Data: 14/12/2026. Correção documental baseada no pin FIPS `v0.5.3` (`f4a5b4a8e61e340e6be7551608109a5c399f8353`) e na qualificação P369. Nenhum teste, build ou candidato foi executado.

## Objetivo, escopo e aceite

Manter o plano comparativo executável e coerente com a constante e a sequência de alias confirmadas no source do pin.

Aceite: substituir a instrução de avançar uma janela de 8192 (incorreta para esse pin), conservar uma sequência que também reproduza o narrowing em `accept`, e deixar explícitos o alvo ARM32, controle 64-bit e controles AEAD.

**Escopo:** linha P292-FIP-01 e adendo deste plano; índices A00. **Risco:** executar um teste fraco que não cruza a condição de reset da bitmap e concluir falsamente que o alias não existe. **Interfaces afetadas:** somente documentação A00; código upstream, snapshots, ADRs, pins, notas e seleção não foram alterados.

## Critério corrigido

O pin define `REPLAY_WINDOW_SIZE = 2048`. A sequência do teste de janela fica: `accept(0)`; `accept(2048)`; `accept(2^32 + 1)`; verificar que `check(0)` é falso. No source defeituoso em 32 bits, o `shift` desde 2048 até `2^32 + 1` ainda é `2^32 - 2047`, maior que 2048, então limpa a bitmap; a distância para o counter antigo `0` depois trunca para 1. Sem o counter intermediário, o avanço direto a partir de 0 trunca para shift 1 e não limpa a bitmap, portanto não reproduz o caso proposto por P369. As fixtures Noise/FMP autenticadas são uma etapa separada do teste unitário de estado.

O critério de execução permanece: teste unitário da janela em processo que reporte `usize::BITS == 32`; controle em 64 bits; fixture pós-handshake Noise e fixture FMP com header/AAD/counter coerentes; ciphertext/tag inválido não pode avançar a janela. A regressão deve falhar na implementação defeituosa em ARM32 e passar após correção revisada. Clippy e cross-compilation não fecham o caso.

P372 corrige o plano P292, não afirma o resultado de teste, não demonstra alcance operacional e não altera o estado A00. P35 e Gate A00 seguem pendentes; notas N/D e nenhum candidato selecionado.

## Referências

- [P292 — plano comparativo](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md).
- [P369 — qualificação da fixture](A00-P369-FIPS-V053-ARM32-REPLAY-FIXTURE-QUALIFICATION-2026-12-14.md).
- [Constante no pin release](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/mod.rs#L87-L93) · [ReplayWindow no pin](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/replay.rs#L31-L84).
