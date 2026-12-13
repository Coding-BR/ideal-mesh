# A00 P211 — cobertura de testes da replay window ARM32 no FIPS `master`

Data: 13/12/2026.

## Objetivo e escopo

Complementar P205 e P206 verificando se os testes-fonte e os jobs públicos de CI exercitam a semântica da replay window em 32 bits. A revisão é estática e usa o SHA upstream `f89d36765d0e2acf028aea2e5a82481036c13052`. Não executei testes, builds ou tráfego e não alterei o repositório upstream.

## Evidência

- Em `ReplayWindow::check`, `diff` é convertido a `usize` antes de comparar com `REPLAY_WINDOW_SIZE` e antes de indexar a bitmap. `accept` faz conversões equivalentes para `shift` e `diff`. [Fonte fixada](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips-core/src/noise/replay.rs#L34-L91).
- O grupo de testes cobre duplicatas e ordem básica, salto de `REPLAY_WINDOW_SIZE + 100`, fronteira, sequência, reset, `u64::MAX`, maior contador honesto e counters anteriores à janela. [Testes-fonte](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips-core/src/noise/tests/mod.rs#L357-L538). Não localizei caso que atravesse `2^32` e então verifique de novo um frame antigo já aceito.
- O job Android instala `armv7-linux-androideabi`, mas sua etapa executa `cargo ndk ... clippy --lib`; ela não roda os testes da replay window. [Job ARMv7](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/.github/workflows/ci.yml#L395-L435).
- A suíte `nextest` geral e `cargo test -p fips-core --features slow-tests` rodam em jobs Ubuntu sem target ARM32. [Suíte geral](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/.github/workflows/ci.yml#L611-L696), [testes de fips-core](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/.github/workflows/ci.yml#L725-L772).
- P206 confirmou sucesso do cross-check Android armv7 no SHA exato, restrito a Clippy/cross-compilation. [P205](A00-P205-FIPS-MASTER-REPLAY-WINDOW-32BIT-RECHECK-2026-12-13.md) registra o achado estático; [P206](A00-P206-FIPS-MASTER-ARMV7-CI-RESULT-RECHECK-2026-12-13.md) delimita o resultado do CI.

## Resultado e limites

Há uma lacuna de regressão: os testes-fonte examinados não cobrem o alias de counter após diferença acima de `2^32`, e o CI ARMv7 compila/verifica a biblioteca sem executar esses testes. Um caso candidato para regressão aceitaria `0`, avançaria a janela para `8192`, avançaria depois para `2^32 + 1` e confirmaria que `0` continua rejeitado. Esse caso é apenas uma proposta derivada da leitura; não foi adicionado nem executado.

Isso não é uma falha observada de teste nem uma evidência independente de exploração. A conclusão estática P205 permanece: em ARM32, o narrowing pode fazer um counter antigo aliasar para dentro da janela depois de um salto autenticado. Recomenda-se cobrir o caso em teste executado em alvo de 32 bits (ou ambiente equivalente que preserve semântica de `usize` de 32 bits) e manter o cross-check de compilação separado da validação de runtime.

Sem alteração de nota, matriz, arquitetura ou adoção. Gate A00 continua pendente.
