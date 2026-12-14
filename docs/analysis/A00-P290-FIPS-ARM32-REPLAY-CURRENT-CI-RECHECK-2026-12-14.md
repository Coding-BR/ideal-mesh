# A00 P290 — rechecagem atual do anti-replay ARM32 no FIPS `master`

Data: 14/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** revalidar P205/P211 no head público atual do FIPS e conferir se o CI concluído desse mesmo commit demonstra execução da replay window em ARM32.

**Escopo:** commit `10c95bf451af0ee4115f55a8a126242eec0b91aa`, limitado a `replay.rs`, testes da replay window, workflow Android e execução pública de CI. Revisão estática; não alterei nem executei o FIPS.

**Risco e interfaces:** a conversão de counters `u64` para `usize` participa da decisão da janela anti-replay e da indexação da bitmap. O risco depende de alvo com `usize` de 32 bits e de frame autenticado dentro do epoch da sessão; não indica bypass de AEAD ou falsificação sem chave.

**Aceite:** confirmar o SHA consultado, localizar a conversão no source atual, verificar se os testes-fonte contêm a sequência de alias acima de `2^32` e distinguir o job ARMv7 de Clippy dos testes executados em runtime.

## Evidência atual

- No SHA consultado, `ReplayWindow::check` converte `diff` antes da comparação com `REPLAY_WINDOW_SIZE` e da indexação. `accept` faz o mesmo com `shift` e com a diferença usada para marcar a bitmap. [Source fixado](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/noise/replay.rs#L49-L90).
- Os testes-fonte atuais cobrem duplicatas, ordem, salto, reset, fronteiras e counters extremos, mas não encontrei uma sequência que atravesse `2^32` e então tente novamente um counter antigo já aceito. [Testes-fonte](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/noise/tests/mod.rs#L357-L538).
- O workflow configura os alvos `aarch64-linux-android` e `armv7-linux-androideabi`; o job Android executa `cargo ndk ... clippy --lib`, sem rodar os testes da replay window em ARMv7. [Workflow fixado](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/.github/workflows/ci.yml#L406-L435).
- A execução pública de CI para esse SHA terminou com sucesso em 14/12/2026; o job Android cross-check também aparece como concluído. Esse resultado demonstra o que o workflow executou, não uma validação de runtime da lógica anti-replay em 32 bits. [Run de CI](https://github.com/jmcorgan/fips/actions/runs/49185745968) · [Job Android](https://github.com/jmcorgan/fips/actions/runs/49185745968/job/151308865277).

## Resultado e limites

P205 continua válido no `master` atual. Com semântica ARM32, uma sequência que marca `0`, avança a janela até `8192` e depois aceita `2^32 + 1` pode zerar a bitmap pelo salto. Uma checagem posterior de `0` calcula `diff = 2^32 + 1`, que se converte em `1` em `usize` de 32 bits; como essa posição está livre, o frame antigo pode ser admitido novamente. A leitura é estática e condicional ao alvo e à aceitação de frames autenticados; não demonstra efeito de aplicação posterior nem exploração prática.

P211 permanece como lacuna de cobertura: o workflow armv7 passa por Clippy, enquanto o teste de regressão sugerido precisa executar com semântica de 32 bits e rejeitar novamente o counter antigo. A correção recomendada é comparar `diff`/`shift` com o tamanho da janela ainda em `u64` antes de converter, seguida por regressão em alvo ARM32 ou ambiente de teste equivalente. Não adicionei nem executei esse teste e não alterei source upstream.

**Arquitetura, matriz e adoção:** sem mudança; notas seguem N/D e Gate A00 permanece pendente. A ficha continua distinguindo o release auditado `v0.5.3` da rechecagem do branch de desenvolvimento.

## Fontes

- [Replay window no commit fixado](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/noise/replay.rs#L49-L90).
- [Testes da replay window no commit fixado](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/noise/tests/mod.rs#L357-L538).
- [Workflow Android no commit fixado](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/.github/workflows/ci.yml#L406-L435).
- [CI público para o commit `10c95bf`](https://github.com/jmcorgan/fips/actions/runs/49185745968).
