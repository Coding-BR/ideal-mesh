# A00 P371 — alcance do CI armv7 no FIPS `maint`

Data: 14/12/2026. Leitura do workflow no SHA `968dc97b8db3041aaba8d63eb764fe5c4941882a` e consulta do Actions público. Nenhum teste ou build foi iniciado localmente.

## Objetivo, escopo e aceite

Determinar se a CI verde registrada para o head atual de `maint` executou a regressão de replay em runtime ARM32, distinguindo os jobs de testes nativos do cross-check Android.

Aceite: fixar o run e SHA observados; confirmar o comando do job armv7 e os jobs que executam unit tests; concluir apenas o que esses alvos demonstram.

**Escopo:** `.github/workflows/ci.yml` em `maint` `968dc97` e GitHub Actions run `49278500386`. **Risco:** converter um cross-check compilado em evidência de execução ARM32. **Interfaces afetadas:** somente documentação A00. Nenhuma seleção, arquitetura, nota ou pin foi alterado.

## Evidência

| Evidência | Resultado observado | O que demonstra |
|---|---|---|
| Workflow `android-check` | instala `aarch64-linux-android` e `armv7-linux-androideabi`; executa `cargo ndk -t arm64-v8a -t armeabi-v7a clippy --lib -- -D warnings`. | Cross-check/Clippy da biblioteca para arm64 e armv7; não executa binário ou teste anti-replay em armv7. |
| Job `Android cross-check (aarch64, armv7)` no run 49278500386 | `completed / success`; única etapa de trabalho relevante `Clippy the library for Android` também passou. | Aquele cross-check terminou com sucesso, sem runtime ARM32. |
| Job `Unit tests` no mesmo run | `completed / success`; o workflow executa `cargo nextest run --all --profile ci` no runner Linux padrão. | A suite correspondente passou naquele runner; não é evidência de execução no target armv7. |
| Job `Unit tests (release build)` | `completed / success`; a etapa registra apenas o teste de resíduo de slot em release. | Não é uma suite ARM32 nem uma regressão de replay. |

O run `49278500386` para o SHA `968dc97` foi concluído com `conclusion: success`. Esse resultado é evidência válida da CI do branch `maint`, mas não valida `usize::BITS == 32` em runtime. A etapa `Clippy the library for Android` não executa `cargo test`, Nextest nem o daemon; a documentação do workflow declara que o job só cross-compila/linta os caminhos Android.

## Conclusão e critério restante

P371 qualifica P370: os testes do commit `a3615284` foram incluídos no CI do branch e a suite Linux passou, porém o job armv7 continua sendo só Clippy. Não houve regressão de replay ARM32 em runtime no run consultado. P369/P370 permanecem a evidência estática do alias e do plano de fixture; P292-FIP-01 requer uma execução com runtime de 32 bits, controle 64-bit, falhas AEAD que não avancem a janela e resultado após correção upstream.

Nenhum teste, build ou emulador foi executado nesta análise; apenas consultamos o resultado já publicado e lemos a definição do workflow. Sem mudança no pin `v0.5.3`, nota, seleção ou Gate A00. P35 segue pendente.

## Referências

- [Workflow CI no SHA `maint`](https://github.com/jmcorgan/fips/blob/968dc97b8db3041aaba8d63eb764fe5c4941882a/.github/workflows/ci.yml).
- [GitHub Actions run 49278500386](https://github.com/jmcorgan/fips/actions/runs/49278500386).
- [P370 — implementação `maint`](A00-P370-FIPS-MAINT-REPLAY-WINDOW-FOLLOWUP-2026-12-14.md) · [P369 — fixture ARM32](A00-P369-FIPS-V053-ARM32-REPLAY-FIXTURE-QUALIFICATION-2026-12-14.md).
