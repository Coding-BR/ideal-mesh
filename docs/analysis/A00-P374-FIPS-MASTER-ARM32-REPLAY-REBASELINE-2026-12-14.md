# A00 P374 — rebaseline ARM32 da replay window no FIPS `master`

Data: 14/12/2026. Revisão estática dos refs públicos observados: release `v0.5.3` (`f4a5b4a8e61e340e6be7551608109a5c399f8353`), `maint` (`968dc97b8db3041aaba8d63eb764fe5c4941882a`) e `master` (`b3f89101f18eb8beeb3b25706df83231d5b9df72`). Nenhum teste, build ou emulador foi executado.

## Objetivo, escopo e aceite

**Objetivo:** revalidar a conclusão P373 contra o `master` atual, sem aplicar a constante da janela de uma branch às demais.

**Escopo:** constante e estado de `ReplayWindow`, testes de replay e workflow CI dos três refs acima. A leitura é somente fonte; não avalia todas as mudanças da refatoração do workspace.

**Risco:** reutilizar a sequência com tamanho de janela errado pode deixar de atravessar o limite que limpa a bitmap e produzir uma regressão fraca. Cross-compilation ARM32 pode aparentar cobertura sem executar estado de 32 bits.

**Interfaces afetadas:** somente documentação A00. Sem mudança de arquitetura, dependências, interfaces, ADR, snapshot, notas ou seleção.

**Aceite:** manter o critério específico do release no P292 e derivar a janela `W` do código de cada branch ao comparar `maint`/`master`; exigir runtime com `usize::BITS == 32` antes de considerar o alias corrigido. Nenhum critério de execução foi satisfeito por este relatório.

## Estado observado por ref

| Ref | ReplayWindow | Janela | Evidência relevante |
| --- | --- | ---: | --- |
| Release `v0.5.3`, `f4a5b4a` | `src/noise/replay.rs` | 2048 | P369/P372 fixam a constante e qualificam a sequência de reprodução. |
| `maint`, `968dc97` | `src/noise/replay.rs` | 2048 | Os três casts antes do limite permanecem, conforme P373. |
| `master`, `b3f8910` | `crates/fips-core/src/noise/replay.rs` | 8192 | `check.diff`, `accept.shift` e `accept.diff` também estreitam para `usize` antes da comparação. A constante está em `crates/fips-core/src/noise/cipher.rs`. |

O `master` reorganizou o código em `crates/fips-core` e aumentou a janela para 8192. A mudança de tamanho não elimina o narrowing: para qualquer `W` observado (2048 ou 8192), após `accept(0)`, `accept(W)` e `accept(2^32+1)`, o salto final `2^32+1-W` ainda excede `W` e limpa a bitmap; depois a distância para `0` trunca para 1 em ARM32. Portanto a sequência P292 continua válida para o release, `maint` e `master` quando cada sequência usa seu próprio `W`.

## Cobertura de teste e CI no `master`

`crates/fips-core/src/noise/tests/mod.rs` tem testes de replay básico, salto grande, limite da janela, sequência, reset, counter máximo, aceitação direta de counter antigo fora da janela e marcação do counter mais antigo dentro da janela. Esses casos dão cobertura útil dos limites normais e da guarda que P370 adicionou; no source dirigido não aparece o alias `2^32`, valor `429496729x` ou verificação de `usize::BITS`.

Em `.github/workflows/ci.yml`, o job Android instala os alvos aarch64 e armv7, mas a etapa correspondente executa `cargo ndk -t arm64-v8a -t armeabi-v7a clippy --lib -- -D warnings`. O job de unidade executa `cargo nextest run --all --profile ci` na matriz de SO; a definição consultada não executa os testes em runtime armv7. A CI declarada, portanto, não fecha o caso de 32 bits.

## Critério branch-aware para P292

Definir `W = REPLAY_WINDOW_SIZE` no ref sob análise: `2048` no release/`maint`; `8192` no `master` observado. Em cada alvo de execução, cobrir separadamente:

1. **`check.diff`:** `accept(0)`, `accept(W)`, `accept(2^32 + 1)`; exigir `check(0) == false`.
2. **`accept.shift`:** `accept(0)`, `accept(2^32 + 1)`; exigir `check(2^32) == true`, pois essa posição está dentro da janela e ainda não foi aceita.
3. **`accept.diff`:** `accept(0)`, `accept(W)`, `accept(2^32 + 1)`; confirmar `check(2^32) == true`, chamar diretamente `accept(0)` fora da janela e confirmar que `check(2^32)` continua verdadeiro.

Executar os casos em processo que reporte `usize::BITS == 32` e em controle 64-bit. Depois, exercitar fixtures autenticadas Noise/FMP e garantir que AEAD inválida não avance a janela. `clippy`, compilação cruzada e os testes atuais de boundary em host não substituem essa execução.

## Resultado e limites

P374 confirma que a lacuna estática observada em P373 também persiste no `master` atual, apesar da refatoração e da janela maior. O P292 permanece centrado no pin release; este adendo evita aplicar `W=2048` ao `master`. Nada aqui é correção implementada, teste executado, falha observada em runtime ou decisão de adoção. P35 e Gate A00 continuam pendentes.

## Referências

- [ReplayWindow no `master` observado](https://github.com/jmcorgan/fips/blob/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips-core/src/noise/replay.rs).
- [Constante do `master`](https://github.com/jmcorgan/fips/blob/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips-core/src/noise/cipher.rs#L79).
- [Testes Noise do `master`](https://github.com/jmcorgan/fips/blob/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips-core/src/noise/tests/mod.rs#L357-L535).
- [Workflow CI do `master`](https://github.com/jmcorgan/fips/blob/b3f89101f18eb8beeb3b25706df83231d5b9df72/.github/workflows/ci.yml#L406-L435).
- [P373 — correção mínima em `maint`](A00-P373-FIPS-MAINT-ARM32-REPLAY-NARROWING-REMEDIATION-2026-12-14.md).
