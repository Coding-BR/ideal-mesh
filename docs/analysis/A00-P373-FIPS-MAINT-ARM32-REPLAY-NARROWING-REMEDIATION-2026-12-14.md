# A00 P373 — recomendação mínima para o narrowing da replay window

Data: 14/12/2026. Revisão estática da branch FIPS `maint` no commit `968dc97b8db3041aaba8d63eb764fe5c4941882a`. Nenhum arquivo do candidato foi alterado e nenhum teste, build ou emulador foi executado.

## Objetivo, escopo e aceite

**Objetivo:** transformar a constatação P370/P372 em uma proposta de correção pequena e revisável para as conversões de `u64` para `usize` na `ReplayWindow`.

**Escopo:** somente `ReplayWindow::check` e os dois ramos de `ReplayWindow::accept` em `src/noise/replay.rs`, mais os critérios documentais do plano P292. A revisão confirma o estado no `maint` atual observado; não propõe enviar patch ao mantenedor nem altera a cópia upstream.

**Risco:** em `usize` de 32 bits, estreitar uma distância grande antes do limite pode fazê-la voltar a um valor dentro da janela. Uma regressão que só rode no host de 64 bits ou que apenas faça cross-compilation pode deixar esse alias sem detecção. A alteração proposta também precisa preservar o comportamento bitmap para diferenças dentro de 2048.

**Interfaces afetadas:** somente documentação A00 neste repositório. Nenhuma interface pública, dependência, ADR, snapshot, nota ou decisão de adoção muda nesta proposta.

**Aceite:** para cada caminho, rejeitar/resetar conforme o limite em `u64` antes do cast; só converter quando o valor for menor que 2048; cobrir execução real com `usize::BITS == 32`, controle 64-bit, estados de bitmap e autenticação Noise/FMP; confirmar que falha AEAD não avança a janela. Esta análise não fecha nenhum desses critérios de execução.

## Código atual observado

O commit `968dc97` mantém três narrowing-before-check:

1. `check`: `diff as usize >= REPLAY_WINDOW_SIZE` antes de indexar a bitmap.
2. `accept`, counter novo: `shift as usize >= REPLAY_WINDOW_SIZE` antes de escolher reset completo ou deslocamento.
3. `accept`, counter antigo/igual: `diff as usize >= REPLAY_WINDOW_SIZE` antes de indexar a bitmap.

Em `check`, por exemplo, `highest - counter = 2^32 + 1` vira `1` em ARM32 e parece estar dentro da janela 2048. O limite precisa ser avaliado no domínio original de `u64`.

## Recomendação mínima

Manter cada diferença/salto como `u64`, compará-la a `REPLAY_WINDOW_SIZE as u64` e só então estreitar o valor comprovadamente dentro da janela:

```rust
let diff = self.highest - counter;
if diff >= REPLAY_WINDOW_SIZE as u64 {
    return false;
}
let diff = diff as usize;
let word_idx = diff / 64;
let bit_idx = diff % 64;
```

No ramo de counter novo de `accept`, aplicar a mesma ordem: `if shift >= REPLAY_WINDOW_SIZE as u64 { reset } else { shift_bitmap(shift as usize) }`. No ramo antigo/igual, comparar `diff` em `u64`, retornar sem alteração quando `diff >= janela`, e calcular índices só após converter o valor limitado. O cast da constante 2048 para `u64` é fixo e representável.

Isso conserva os índices e as operações existentes para diferenças `< 2048`; o único fluxo de controle alterado é o tratamento de distâncias que já estão fora da janela. A recomendação não define um teto para counters futuros autenticados e não resolve outras questões de rekey/disponibilidade descritas em P83/P250.

## Casos de regressão a executar após implementação upstream

Casos de estado isolado, cada qual em processo com `usize::BITS == 32` e em controle 64-bit:

1. **`check` e reset de janela:** aceitar `0`, `2048`, `2^32 + 1`; exigir `check(0) == false`. Na implementação ARM32 atual, a sequência limpa a bitmap no salto desde 2048, mas o `diff` de `check(0)` trunca para 1 e o counter antigo é admitido.
2. **Narrowing do salto em `accept`:** aceitar `0`, depois `2^32 + 1`; exigir que `check(2^32) == true`, pois esse counter está dentro da janela recente e ainda não foi aceito. Sem comparar `shift` antes do cast em ARM32, o salto pode virar 1 e mover a marca de `0` para o bit 1, rejeitando incorretamente `2^32`.
3. **Guarda de `accept` para counter antigo:** após `accept(0)`, `accept(2048)` e `accept(2^32 + 1)`, confirmar que `check(2^32) == true`; chamar diretamente `accept(0)` fora da janela; confirmar que `check(2^32)` continua verdadeiro. Isso verifica que o ramo antigo não aliasa `diff` e altera a bitmap. É uma propriedade da API interna de estado, mesmo que o fluxo normal chame `accept` somente após `check` e AEAD válida.
4. **Limites e controles criptográficos:** manter casos em `window - 1`, `window` e replay duplicado; em fixtures Noise pós-handshake e FMP, confirmar a mesma rejeição com counters/headers/AAD coerentes e confirmar que autenticação inválida não avança a janela. Separar estas fixtures do teste unitário do estado.

Para ARM32, o runner precisa executar o binário de teste e reportar `usize::BITS == 32`; Clippy, compilação cruzada ou teste executado só em 64 bits não satisfazem o aceite. A análise estática não prevê que o patch compilará nem que os testes passarão.

## Resultado e limites

P373 recomenda uma mudança local e uniforme nos três casts. Não é uma correção implementada, aceita pelo upstream ou validada por execução. Não altera o pin release `v0.5.3`, não demonstra alcance operacional de counter alto e não muda notas ou seleção de candidato. P35 e Gate A00 continuam pendentes.

## Referências

- [P370 — follow-up de `maint`](A00-P370-FIPS-MAINT-REPLAY-WINDOW-FOLLOWUP-2026-12-14.md).
- [P372 — critério ARM32 corrigido](A00-P372-P292-FIP01-ARM32-CRITERION-CORRECTION-2026-12-14.md).
- [P292 — plano de validação](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md).
- [ReplayWindow no commit revisado](https://github.com/jmcorgan/fips/blob/968dc97b8db3041aaba8d63eb764fe5c4941882a/src/noise/replay.rs).
- [Issue/PR e CI scope registrados em P371](A00-P371-FIPS-MAINT-ARM32-CI-SCOPE-2026-12-14.md).
