# A00 P296 — caminho de produção do replay ARM32 no FIPS v0.5.3

Data: 14/12/2026. **Leitura estática do pin f4a5b4a8e61e340e6be7551608109a5c399f8353; nenhum código upstream foi executado nem alterado.** Não é demonstração de exploração remota nem conclusão sobre alcance por um peer honesto. Gate A00 permanece PENDENTE.

## Objetivo e método

P292-FIP-01 já exige uma regressão da replay window em ARM32. Esta análise confere se o narrowing encontrado na implementação alcança os caminhos de sessão Noise e de dados FMP do release, e delimita o que os testes e o CI versionados realmente cobrem. Foram lidos os arquivos fixados abaixo; não houve build, teste, simulação, emulação ou execução do daemon.

## Caminho e sequência do contador

Em ReplayWindow, check calcula a distância em u64 e, para consultar o bitmap, converte essa distância para usize. Em um alvo de 32 bits, essa conversão descarta os bits superiores. accept limpa a janela quando o salto é pelo menos o tamanho da janela e move o maior contador. [Implementação fixada: replay.rs](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/replay.rs#L33-L86).

Correção P369: o pin define `REPLAY_WINDOW_SIZE = 2048` em `src/noise/mod.rs`; a referência anterior a 8192 posições estava incorreta. A sequência abaixo continua válida com o tamanho efetivo:

1. Aceitar counter 0.
2. Aceitar um frame autenticado com counter 2048, que desloca/limpa a bitmap no limite da janela real.
3. Receber um frame autenticado com counter 4294967297 (2^32 + 1). `check` o considera maior. Como `shift = 2^32 - 2047` ainda cabe no `usize` de 32 bits e supera 2048, `accept` limpa o bitmap.
4. Reapresentar o frame autenticado antigo de counter 0. A distância matemática é 4294967297, mas sua conversão para `usize` de 32 bits resulta em 1. A checagem consulta a posição 1 do bitmap recém-limpo, em vez de reconhecer que o counter está muito atrás; portanto, esse replay pode passar pela janela.

Isso depende de frames autenticados e de estado de sessão. O caminho não demonstra falsificação de AEAD nem bypass de autenticação: Noise e FMP só atualizam o estado anti-replay depois da descriptografia autenticada. O efeito analisado é a possível aceitação repetida de um frame antigo quando um counter alto já foi aceito. P297 confirma estaticamente que o gatilho de rekey FMP não é um hard stop do counter, mas não prova retries contínuos em deployment nem alcance por um peer honesto. [Análise de alcance do counter no release](A00-P297-FIPS-V053-FMP-COUNTER-REKEY-REACHABILITY-2026-12-14.md).

## Caminhos de produção examinados

**Noise.** decrypt_with_replay_check consulta a janela, tenta abrir o ciphertext e chama accept somente após sucesso. A variante com AAD mantém a mesma ordem. Assim, a janela defeituosa pode decidir incorretamente sobre counters antes de AEAD, mas um counter novo só passa a compor o estado após autenticação. [Sessão Noise fixada: session.rs](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/session.rs#L105-L160).

**Dados FMP.** O worker lê o counter de 64 bits do cabeçalho, chama fmp_replay.check, usa o counter na nonce, autentica/abre o frame com o cabeçalho como AAD e chama accept apenas no sucesso. O caminho de produção, portanto, compartilha a conversão da ReplayWindow; a leitura estática não encontrou proteção alternativa de 64 bits no worker. [Worker FMP fixado: decrypt_worker.rs](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/decrypt_worker.rs#L420-L475).

## Cobertura encontrada

Os testes de replay cobrem salto maior que a janela, fronteiras e duplicata normal de sessão. A revisão do arquivo de testes não encontrou a sequência que cruza 2^32 nem a reaceitação de um counter antigo após um frame alto autenticado. Os testes do worker também cobrem falhas de AEAD e flags FMP, mas não esse alias de counter. Isso delimita os casos examinados; não afirma cobertura zero de todo o repositório. [Testes Noise fixados](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/tests.rs#L285-L435) · [Worker e testes locais](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/decrypt_worker.rs#L420-L560).

No workflow do pin, o job Android configura armv7 e roda Clippy da biblioteca, sem executar a regressão anti-replay em runtime ARM32. O job Linux executa Nextest, mas nesse alvo usize tem 64 bits e a conversão descrita não reproduz o alias ARM32. Compilar para ARM32 ou rodar Clippy também não demonstra o comportamento em runtime. [CI Android ARM32](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/ci.yml#L185-L220) · [CI Linux](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/ci.yml#L350-L399).

## Evidência necessária e estado

Refinar P292-FIP-01 para executar em runtime de 32 bits: primeiro, teste unitário da janela para o alias acima de 2^32; depois, fixture de sessão e do worker FMP que autentique um frame com counter alto e tente reapresentar um frame antigo válido. Registrar alvo real e largura de usize, resultado antes/depois de eventual correção e confirmação de que falhas de AEAD não avançam a janela. Cross-compilation, Clippy ou execução somente em 64 bits não fecham o caso.

Esta análise não altera P205/P211/P290, não afirma o resultado do ensaio pendente e não propõe correção sem revisão upstream. Notas permanecem N/D, nenhum candidato foi escolhido e o Gate A00 segue PENDENTE. Nenhum teste, build ou script foi executado.

## Referências do projeto

- [P292 — plano comparativo, caso P292-FIP-01](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md).
- [P290 — rechecagem no master](A00-P290-FIPS-ARM32-REPLAY-CURRENT-CI-RECHECK-2026-12-14.md).
- [P205 — análise ARM32](A00-P205-FIPS-MASTER-REPLAY-WINDOW-32BIT-RECHECK-2026-12-13.md) · [P211 — cobertura ARM32](A00-P211-FIPS-REPLAY-WINDOW-32BIT-TEST-COVERAGE-REVIEW-2026-12-13.md).
