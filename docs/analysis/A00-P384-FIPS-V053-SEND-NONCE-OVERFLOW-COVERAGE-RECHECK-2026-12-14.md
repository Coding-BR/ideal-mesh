# A00 P384 — cobertura do overflow terminal do nonce de envio no FIPS v0.5.3

Data: 14/12/2026. Rechecagem estática do critério terminal em P292-FIP-03; nenhum teste ou build foi criado ou executado.

## Objetivo e aceite

Determinar se a cobertura `u64::MAX` existente exercita o erro terminal do nonce de envio ou apenas a replay window de recepção. Aceite: confirmar os dois guards de envio do pin, classificar os casos encontrados na árvore Rust completa e propor regressões separadas para cifra inline e reserva de counter pelo worker.

## Revisão fixada e método

FIPS v0.5.3, commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`. Checkout estático da árvore `src` nesse SHA (343 arquivos Rust), com busca por `NonceOverflow`, `advance_nonce`, `take_send_counter`, atribuições/leituras de nonce e `u64::MAX`, seguida de leitura dos trechos Noise e fixtures correspondentes. Nenhum binário, teste, build ou script foi executado.

## Evidências

1. **O caminho inline tem guarda explícita e não incrementa no erro.** `CipherState::advance_nonce` retorna `NoiseError::NonceOverflow` quando o nonce já é `u64::MAX`; somente abaixo do limite copia o valor e incrementa. `encrypt`, `encrypt_with_aad` e o caminho legado de cifra chamam essa rotina. [Implementação fixada](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/mod.rs#L288-L405).

2. **O caminho de reserva para worker mantém uma guarda independente.** `NoiseSession::take_send_counter` também recusa quando o nonce interno já é `u64::MAX`; para valores menores, devolve o atual e incrementa. A busca na árvore inteira localizou os dois pontos de retorno de `NonceOverflow`, nas rotinas de envio inline e de reserva. [Reserva da sessão](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/session.rs#L183-L197).

3. **O teste de sequência de cifra não chega ao limite.** `test_cipher_state_nonce_sequence` começa em zero, cifra duas mensagens e confirma apenas os estados 0, 1 e 2. Na árvore pesquisada, não foi localizada fixture que inicialize o nonce de envio perto do limite ou verifique `NoiseError::NonceOverflow`. [Teste da sequência normal](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/tests.rs#L191-L203).

4. **Os testes Noise com `u64::MAX` são da recepção.** Os três casos relevantes consultam ou aceitam valores na `ReplayWindow`; um deles comenta que `take_send_counter` recusa o máximo, mas não chama o método. A fixture `node/tests/bloom.rs` chama `take_send_counter` mil vezes para adiantar counters de uma sessão e exercitar relatórios MMP; não testa a fronteira terminal. [Testes da ReplayWindow](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/tests.rs#L391-L423) · [reserva ordinária na fixture MMP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/bloom.rs#L1511-L1518).

## Critérios futuros para P292-FIP-03

Manter o limite terminal separado da janela de replay, do rekey próximo a `2^32` e da semântica FMP integrada. Com material sintético numa fixture `cfg(test)` que semeie o counter por acesso interno:

1. **Cifra inline:** começar em `u64::MAX - 1`; confirmar que a cifra desse counter é bem-sucedida e que o estado passa a `u64::MAX`. A chamada seguinte deve retornar exatamente `NonceOverflow` e deixar o estado em `u64::MAX`, sem wrap.
2. **Reserva para worker:** iniciar a sessão em `u64::MAX - 1`; `take_send_counter` deve devolver esse valor, a reserva seguinte deve retornar exatamente `NonceOverflow` e o estado não deve avançar nem voltar a zero. Se a fixture envolver o encrypt worker, confirmar também que nenhuma reserva/ciphertext é produzido após a recusa.

Os dois casos são necessários porque a cifra inline e a reserva multi-thread usam guards distintos. Uma regressão só de `ReplayWindow`, um teste com `u64::MAX - 1` apenas na recepção, ou o limiar `after_messages` do FMP não prova o overflow de envio.

## Conclusão e limites

P384 confirma uma lacuna de cobertura estática no recorte pesquisado: as duas rotinas de envio possuem guarda terminal, mas os testes existentes consultados não exercitam a fronteira nem verificam o erro de overflow. Isso não demonstra defeito no guard nem comportamento em runtime. P292-FIP-03 permanece pendente; ARM32, replay autenticado Noise/FMP, envio durante retry sem cutover e cutover seguem como casos separados. Notas N/D, sem seleção ou mudança de arquitetura. Gate A00 e aceite P35 permanecem pendentes.
