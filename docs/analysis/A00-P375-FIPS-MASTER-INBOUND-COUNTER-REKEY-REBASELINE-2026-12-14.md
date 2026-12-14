# A00 P375 — counter inbound e rekey no FIPS `master` atual

Data: 14/12/2026. Rebaseline estática no FIPS `master` `b3f89101f18eb8beeb3b25706df83231d5b9df72`, posterior ao source de P250 (`10c95bf`). Nenhum teste, build, emulador ou tráfego foi executado.

## Objetivo, escopo e aceite

**Objetivo:** verificar se a refatoração atual mudou o alcance de counters de receive altos ou os limites de rekey descritos em P83/P250/P251.

**Escopo:** parse do header FMP, `FrameHint`, trial/open/mark da sessão, `ReplayWindow` e predicados de rekey/teardown. A leitura cobre o FMP de produção no source citado; não estima frequência operacional ou impacto em deployment.

**Risco:** confundir o limite do counter local de envio com limite de counter remoto recebido; concluir que rekey impede um counter alto sem verificar qual contador o gatilho realmente observa.

**Interfaces afetadas:** somente documentação A00. Sem mudança de arquitetura, chaves, política de confiança, dependências, ADR, snapshot, nota ou seleção.

**Aceite:** identificar se há teto/limite de avanço de receive antes da AEAD, quando o counter é marcado e se os thresholds do decisor consultam RX ou TX; separar observação estática de efeito demonstrado. O relatório fecha somente essa leitura de source no SHA observado.

## Fluxo de recepção observado

1. `EncryptedHeader::parse` lê o campo monotônico de 64 bits do header FMP; `frame_hint` o copia para `FrameHint.counter`. O header de 16 bytes é o AAD da AEAD.
2. `Epoch::trial` recusa counters abaixo de um floor configurado ou quando `session.fresh(counter)` é falso. `NoiseKeys::fresh` encaminha a `NoiseSession::check_replay`, que usa `ReplayWindow::check`.
3. Para um counter acima de `highest`, `ReplayWindow::check` retorna verdadeiro, exceto para `u64::MAX`; não há comparação contra um teto de avanço nem contra `Config.hard` nesse caminho.
4. `NoiseKeys::open` autentica/decripta com o counter explícito e o header como AAD. A máquina marca o counter somente após o frame autenticado ser aceito (`step_frame` steady ou `frame`/apply), atualizando a janela.

Assim, o código observado permite estaticamente que uma sessão que conhece a chave envie uma AEAD válida com counter muito à frente (até `u64::MAX - 1`), e esse counter pode ser marcado após autenticação. Isso exige peer autenticado capaz de criar a AEAD; não é um bypass por pacote não autenticado nem demonstra alcance contra um peer honesto.

## O que os limites de rekey observam

`SessionKeys::sent()` lê `NoiseSession::current_send_counter()`. `start_kind` compara esse valor local com `messages` e `soft`; os outros gatilhos consultados são temporais, `due` ou silêncio. O teardown/recusa em `hard` também compara `session.sent()`. No default atual FMP, `messages = 1 << 16`, `soft = 1 << 62` e `hard = u64::MAX - (1 << 20) + 1`.

O caminho revisado não usa `highest_received_counter()` para acionar rekey ou aplicar `hard` ao RX. Portanto um counter alto recebido, por si só, não alcança o gatilho counter-based de rekey. Isso não cancela um rekey iniciado por tempo/silêncio ou pelo próprio peer, nem prova que a sessão ficará sem recuperação.

## Efeito e limite da conclusão

Uma AEAD válida que avance `highest` torna counters antigos fora de `REPLAY_WINDOW_SIZE = 8192` inelegíveis naquela janela; qualquer frame atrasado nessa faixa é recusado conforme a semântica anti-replay. Perto do teto, o teste-fonte atual espera que `u64::MAX - 1` seja aceito e `u64::MAX` seja recusado; um sender normal também não reserva `u64::MAX`. Um peer que escolha deliberadamente um nonce alto pode, portanto, esgotar o espaço de avanço para counters maiores no epoch corrente; counters menores ainda dentro da janela podem ser aceitos se não vistos. A recuperação depende de cutover/rekey por outra condição ou nova sessão; frequência, duração e impacto de aplicação não foram medidos.

Classificação: comportamento condicional de disponibilidade para peer que já possui as chaves do epoch; nenhuma quebra de confidencialidade, falsificação sem chave ou elevação de privilégio foi demonstrada. É questão separada da correção ARM32 P373: comparar antes de converter impede o alias, mas não impõe um gap máximo para counter remoto. Qualquer limite de avanço precisa ser decidido junto com tolerância a reordenação e pode alterar interoperabilidade.

## Critérios complementares para uma futura execução

- Manter separados: caso de narrowing ARM32 P292/P374; counter alto autenticado; `u64::MAX - 1` e `u64::MAX`; rekey acionado por counter de envio local; e rekey por tempo/silêncio.
- Se a política exigir um teto de RX, definir antes o máximo de avanço permitido e como tratar reordenação; testar que counter acima do teto não altera `highest`, que AEAD inválida não altera a janela e que uma sessão segue recuperável pelo mecanismo de rekey escolhido.
- Não tratar o teste-fonte `test_replay_window_accepts_highest_counter_an_honest_peer_can_send` como execução de pacote autenticado com counter forjado; ele verifica a semântica unitária da janela.

## Referências

- [FMP header e counter](https://github.com/jmcorgan/fips/blob/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips-core/src/proto/fmp/wire.rs#L344-L380).
- [Conversão do header em `FrameHint`](https://github.com/jmcorgan/fips/blob/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips/src/node/dataplane/encrypted.rs#L40-L50).
- [Trial: fresh antes de autenticar](https://github.com/jmcorgan/fips/blob/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips-core/src/proto/rekey/epoch.rs#L190-L204).
- [NoiseKeys fresh/open/mark e reserva TX](https://github.com/jmcorgan/fips/blob/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips-core/src/proto/rekey/keys.rs#L90-L130).
- [Gatilhos por counter de envio](https://github.com/jmcorgan/fips/blob/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips-core/src/proto/rekey/machine.rs#L2810-L2868) · [limite hard de envio](https://github.com/jmcorgan/fips/blob/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips-core/src/proto/rekey/machine.rs#L2910-L2945).
- [Defaults FMP](https://github.com/jmcorgan/fips/blob/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips-core/src/proto/rekey/params.rs#L120-L150).
- [P83 — replay versus rekey no release](A00-P83-FIPS-REPLAY-WINDOW-REKEY-REACHABILITY-REVIEW-2026-12-11.md) · [P250 — rebaseline anterior](A00-P250-FIPS-MASTER-REPLAY-REKEY-COUNTER-REACHABILITY-2026-12-13.md) · [P251 — alcance do TX FMP](A00-P251-FIPS-FMP-PRODUCTION-SEND-REKEY-TEST-COVERAGE-2026-12-13.md).
