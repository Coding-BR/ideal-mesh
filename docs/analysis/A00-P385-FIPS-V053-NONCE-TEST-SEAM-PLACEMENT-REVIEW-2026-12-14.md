# A00 P385 — ponto de teste interno para a fronteira de nonce no FIPS v0.5.3

Data: 14/12/2026. Qualificação de implementação dos critérios propostos em P384; somente leitura estática, sem teste, build ou alteração no candidato.

## Objetivo e aceite

Verificar se os testes terminais P384 precisam de método/setter test-only na API ou se podem semear o nonce usando visibilidade interna existente. Aceite: indicar um ponto de teste que alcance a cifra FMP inline e a reserva de counter para worker, sem ampliar API de produção, e delimitar o que esse teste unitário não cobre.

## Revisão fixada e método

FIPS v0.5.3, commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`. Leitura estática de `noise/mod.rs`, `noise/session.rs`, `noise/tests.rs` e `node/encrypt_worker.rs`, focada em privacidade dos campos, construtor da sessão e roteamento dos testes. Nenhum código foi modificado ou executado.

## Constatações

1. **A suíte atualmente carregada em `noise/mod.rs` é um módulo irmão de `session`, não um submódulo de `session`.** `CipherState.nonce` tem visibilidade `pub(super)`, portanto um teste descendente de `noise` pode acessar esse campo. Porém, `NoiseSession.send_cipher` não tem qualificador de visibilidade e é privado ao módulo `noise::session`; um teste em `noise/tests.rs` não pode semeá-lo diretamente. [Campo `nonce` e inclusão de `noise/tests.rs`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/mod.rs#L198-L210) · [módulo de teste existente](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/mod.rs#L535-L537) · [campos privados de `NoiseSession`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/session.rs#L18-L47).

2. **O ponto mínimo é um módulo `#[cfg(test)]` aninhado em `noise/session.rs`.** Ali, um fixture pode construir `NoiseSession` com `from_handshake` e chaves/identidade sintéticas, depois atribuir `session.send_cipher.nonce = u64::MAX - 1` dentro do próprio módulo que possui o campo. Dois testes independentes podem chamar `session.encrypt_with_aad` e `session.take_send_counter`, confirmar a última operação válida, exigir `NoiseError::NonceOverflow` na seguinte e observar que o valor continua em `u64::MAX`. Isso usa visibilidade privada já existente; não requer tornar o campo público nem adicionar setter test-only. [Construtor e cifra com AAD](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/session.rs#L43-L137) · [reserva e guard do worker](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/session.rs#L183-L197).

3. **Esse módulo testa as duas rotas Noise, mas não o efeito no despacho Node.** O caminho FMP inline chama `NoiseSession::encrypt_with_aad`; a rota fora de tarefa obtém a chave clonada e exige um counter já reservado. Provar que, em `Node`, a falha de reserva não enfileira job e não envia datagrama exige uma fixture integrada separada; P385 não a considera coberta pelo teste unitário. [Encrypt worker](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/encrypt_worker.rs#L95-L123) · [uso inline/reserva no Node](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/mod.rs#L3779-L3831).

## Consequência para P384 e P292-FIP-03

P384 continua correto quanto à lacuna de cobertura, mas o termo “seam” pode sugerir uma API auxiliar desnecessária para o caso terminal. Para esses testes, a posição recomendada é uma fixture privada no próprio `noise/session.rs`; os campos permanecem privados e código normal não recebe setter. A mesma abordagem pode cobrir o método `encrypt_with_aad` efetivamente usado pelo FMP inline. A camada Node/worker integrado permanece um caso distinto.

Essa conclusão é desenho estático de localização e acesso; não foi compilada. P292-FIP-03, P35 e Gate A00 permanecem pendentes. Sem nota, seleção, dependência, mudança arquitetural ou patch upstream.
