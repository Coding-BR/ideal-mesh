# A00 P379 — alcance por época do counter RX alto no FIPS

Data: 14/12/2026. Leitura estática dos dois pins registrados: FIPS master em b3f89101f18eb8beeb3b25706df83231d5b9df72 e release v0.5.3 em f4a5b4a8e61e340e6be7551608109a5c399f8353. Nenhum candidato ou teste foi executado.

## Objetivo, escopo e aceite

**Objetivo:** verificar se um counter RX autenticado muito alto afeta somente a sessão/época que o aceitou ou se seu piso de replay atravessa rekey e uma nova sessão.

**Escopo:** propriedade da ReplayWindow, criação de NoiseSession após handshake, cutover entre sessão corrente/pending/anterior e testes-fonte relacionados no master e no release v0.5.3.

**Risco:** tratar o highest RX como estado global permanente do peer levaria a superestimar a persistência do efeito; afirmar que rekey apaga imediatamente qualquer impacto ignoraria a época anterior mantida durante drain.

**Interfaces afetadas:** somente documentação A00 e critérios futuros do plano P292. Sem alteração de código, arquitetura, chaves, política de confiança, dependências, SPEC, ADR, snapshots, notas ou seleção.

**Aceite:** rastrear em source quando nasce uma janela nova, como a janela antiga é conservada no cutover e se a cobertura localizada combina counter RX alto autenticado com rekey/reconexão. Distinguir conclusão estática de comportamento testado em runtime.

## Resultado estático

### FIPS master b3f8910

1. A documentação de Epoch declara que estado derivado das chaves, inclusive a ReplayWindow contida na sessão, pertence à época; um frame autenticado atualiza somente a época que o autenticou. Epoch::trial consulta a sessão daquela época.
2. Epoch::new recebe a NoiseSession produzida por um handshake concluído. NoiseSession::from_handshake inicializa ReplayWindow::new(). Portanto, a sessão recém-criada para um novo epoch começa com janela própria, sem copiar o highest da sessão anterior.
3. A época anterior pode continuar em Drain para receber frames atrasados. Essa retenção conserva a janela anterior junto com a sessão antiga; não a transfere para a nova época. Depois da expiração do drain, a época antiga é descartada.
4. Um handshake novo também constrói uma nova NoiseSession pela mesma origem. Assim, a conclusão vale para rekey e para uma nova sessão que realmente complete um novo handshake. Não implica que o peer aceite automaticamente qualquer reconexão ou que o cutover operacional sempre se conclua.

Fontes: [epoch.rs — propriedade por época e trial](https://github.com/jmcorgan/fips/blob/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips-core/src/proto/rekey/epoch.rs#L1-L9) · [criação e trial da época](https://github.com/jmcorgan/fips/blob/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips-core/src/proto/rekey/epoch.rs#L159-L202) · [NoiseSession cria janela vazia](https://github.com/jmcorgan/fips/blob/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips-core/src/noise/session.rs#L47-L63) · [replay.rs](https://github.com/jmcorgan/fips/blob/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips-core/src/noise/replay.rs#L60-L80).

### Release v0.5.3

O release mantém a ReplayWindow dentro de NoiseSession e a inicializa vazia ao construir a sessão do handshake. No cutover, promote_pending move a sessão corrente para previous_noise_session e instala pending_new_session como corrente. Logo, o novo epoch usa sua própria janela; a janela deslocada continua associada à sessão anterior enquanto ela permanecer no drain, e complete_drain a remove. Isso é consistência de estrutura do source pinado, não uma medição da recuperação em deployment.

Fontes: [session.rs — janela nova na NoiseSession](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/session.rs#L43-L60) · [session/mod.rs — promoção e drain](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/session/mod.rs#L1040-L1126) · [session/mod.rs — encerramento do drain](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/session/mod.rs#L1188-L1195).

## Relação com P375 e limites

P375 continua correto sobre o efeito dentro da época atual: counter futuro só afeta a janela depois de autenticar, e os thresholds counter-based de rekey consultam TX local. Esta rechecagem qualifica o alcance temporal: o estado anti-replay alto não vira um piso global que a nova NoiseSession herda; ele permanece na sessão/época antiga, inclusive se ela for mantida temporariamente para drain.

Isso não prova que um counter alto cause indisponibilidade, que o rekey ocorra logo depois, que ambos os peers façam cutover no mesmo instante ou que a conexão se recupere dentro de um prazo. Um peer que possui a chave ainda pode avançar a janela antiga e afetar frames atrasados daquela época. O efeito não se aplica a um emissor sem a chave e não contorna AEAD.

## Cobertura de testes-fonte localizada

- No release v0.5.3, decrypt_forged usa counter de header a partir de 1.000.001, mas ciphertext aleatório que falha AEAD; o caso inline depois autentica heartbeat genuíno. É controle integrado de high-counter não autenticado, não a sequência de counter válido alto com rekey. [P380](A00-P380-FIPS-V053-HIGH-COUNTER-TEST-COVERAGE-RECHECK-2026-12-14.md) detalha a cobertura release.
- O teste master test_replay_window_accepts_highest_counter_an_honest_peer_can_send verifica a fronteira unitária da ReplayWindow; não injeta counter autenticado muito alto num link FMP e não percorre rekey.
- Os testes master de rekey_parity cobrem divergência de K-bit, peer reiniciado e cutover/pending; nas buscas dirigidas e arquivos revisados, não foi localizada uma sequência integrada com injeção de counter RX alto autenticado antes do cutover.
- O teste restart_replay cobre replay de msg1 de handshake após reinício; isso não testa replay de frame FMP cifrado com counter alto.
- Resultado: propriedade e isolamento são apoiados pela estrutura estática, mas a regressão integrada de counter alto + rekey/reconexão ainda precisa de execução em fixture de teste. Esta conclusão de cobertura é limitada às fontes e buscas dirigidas descritas.

Fontes: [teste unitário da janela no master](https://github.com/jmcorgan/fips/blob/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips-core/src/noise/tests/mod.rs#L482-L495) · [testes master de rekey parity](https://github.com/jmcorgan/fips/blob/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips/src/node/tests/rekey_parity.rs) · [restart_replay](https://github.com/jmcorgan/fips/blob/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips/src/node/tests/restart_replay.rs).

## Complemento proposto para P292

Propor P292-FIP-04 como caso separado, sem escolher política de produto nem alterar o pin:

1. Na época A, tentar primeiro um frame de counter alto H com AEAD inválida e confirmar que a janela não avança. Em seguida, enviar H com AEAD válida; confirmar que a sessão A marca H e recusa um frame atrasado que ficou fora da janela.
2. Completar um rekey pelo caminho controlado disponível ao pin. Na nova sessão B, confirmar aceitação do primeiro frame legítimo de counter baixo; confirmar separadamente que um frame da época A ainda é julgado pela janela antiga enquanto o drain permitir.
3. Depois de terminar o drain e também após um handshake novo de reconexão, confirmar que a sessão nova não herda o highest RX da antiga.
4. Registrar índices das sessões/épocas, highest antes/depois e motivo de recusa, sem material de chave. Não usar o teste unitário da janela como substituto para essa sequência integrada.

O release v0.5.3 e o master usam tamanhos diferentes de ReplayWindow, conforme P374/P369; fixtures e expectativas devem seguir cada pin separadamente. Execução fica condicionada aos gates A00/P35 e à revisão humana já exigida. Não foram executados build, teste, emulador, benchmark, tráfego ou código candidato nesta rechecagem.

## Conclusão

O counter RX alto é estado local à NoiseSession/época que autenticou o frame. Uma sessão nova formada por rekey ou novo handshake começa com ReplayWindow nova. Durante o drain, a sessão anterior retém sua própria janela e pode continuar recusando frames antigos fora dela. Falta a sequência de integração que demonstre essa transição em runtime; P375 continua sem alegação de impacto operacional ou duração de recovery.

Sem mudança de arquitetura, notas, seleção, ADR, SPEC ou snapshot. Gate A00 e aceite P35 permanecem pendentes.
