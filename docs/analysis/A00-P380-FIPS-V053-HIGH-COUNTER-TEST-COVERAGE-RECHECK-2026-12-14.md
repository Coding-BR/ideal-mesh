# A00 P380 — cobertura release para counter FMP alto no FIPS v0.5.3

Data: 14/12/2026. Rechecagem estática complementar à P379, restrita a testes-fonte do pin FIPS v0.5.3 f4a5b4a8e61e340e6be7551608109a5c399f8353. Nenhum teste, build ou candidato foi executado.

## Objetivo, escopo e aceite

**Objetivo:** fechar a comparação de cobertura release que faltou na P379 e separar frames com header alto mas AEAD inválida de frames autenticados com counter alto.

**Escopo:** testes Noise ReplayWindow, decrypt_forged, session e rekey_parity relevantes para alta de counter e transição de sessão no pin release.

**Risco:** interpretar uma tentativa forjada com counter alto como evidência de uma AEAD válida nesse counter, ou tratar teste unitário de janela como teste integrado de rekey.

**Interfaces afetadas:** somente documentação A00 e refinamento do caso futuro P292-FIP-04. Sem alteração de código, SPEC, ADR, snapshot, dependência, nota ou seleção.

**Aceite:** identificar o que o release já exercita para header alto não autenticado e o que ainda não foi localizado para counter autenticado seguido de cutover.

## Evidência nos testes do release

### Counter alto com ciphertext inválido

No arquivo decrypt_forged.rs, FIRST_COUNTER é 1.000.000. O helper forged_frame grava o counter no header FMP, mas preenche o ciphertext com bytes aleatórios, de modo que a AEAD falha em qualquer sessão. Os testes enviam 25 desses frames por caminhos inline e worker; o caso inline então recebe o heartbeat legítimo do peer e verifica que ele autentica e zera a contagem de falhas. Há também um caso TCP com uma segunda conexão. Isso comprova cobertura de frames de header alto sem autenticação e do comportamento posterior do link; não demonstra que uma AEAD válida com esse counter possa mover a janela.

Fonte: [builder e counter 1.000.000](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/decrypt_forged.rs#L30-L46) · [frames inline e heartbeat legítimo](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/decrypt_forged.rs#L91-L160) · [caminho worker](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/decrypt_forged.rs#L164-L220) · [TCP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/decrypt_forged.rs#L264-L323).

### Janela unitária e transição de sessão

Os testes Noise incluem salto grande, limite de janela, reset, u64::MAX e a fronteira u64::MAX - 1, mas manipulam ReplayWindow diretamente. Não passam um frame com AEAD válida por FMP.

Os testes node de rekey_parity cobrem cutover/pending, K-bit e peer reiniciado com tráfego normal. Os testes em session também distinguem frames na sessão anterior dos frames na sessão nova para métricas MMP. Essa separação cobre outros estados da sessão; não injeta counter alto autenticado na ReplayWindow antes do cutover. A busca dirigida nesses arquivos e em decrypt_failure não localizou a sequência integrada.

Fontes: [testes unitários de replay](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/tests.rs#L285-L430) · [rekey_parity](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/rekey_parity.rs#L286-L380) · [sessão anterior e MMP novo](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/session.rs#L2242-L2345).

## Consequência para P379/P292

A conclusão estrutural P379 continua a mesma. A nova evidência melhora a delimitação: o release já tem um controle integrado de ciphertexts inválidos com headers de counter alto, mas não a regressão de uma AEAD válida de counter alto seguida por rekey, drain e novo counter baixo.

Manter P292-FIP-04 focado na transição autenticada. O controle forged high-counter do release pode ser registrado como cobertura preexistente separada; ele não substitui a sequência válida. Nos pins de release e master, fixtures devem manter as respectivas janelas e provar qual sessão/época autenticou cada frame. Nenhuma política de gap ou tolerância a reordenação é decidida aqui.

## Limites e conclusão

A cobertura existente reduz a lacuna para uma pergunta precisa: que frames atrasados da sessão A são aceitos após um counter alto autenticado, e a sessão B começa sem herdar o piso de A depois do cutover? O source indica isolamento das janelas por sessão, mas a integração não foi demonstrada em execução. Não se infere dano operacional, duração de recovery ou falha de segurança a partir da lacuna de teste.

Sem mudança de arquitetura, notas, seleção, ADR, SPEC ou snapshot. Gate A00 e aceite P35 permanecem pendentes.
