# A00 P249 — impacto downstream do replay ARM32 no FIPS `master`

Data: 13/12/2026.

## Objetivo e escopo

Complementar P205/P211 rastreando o que acontece depois que a janela FMP aceita novamente um frame antigo. Fonte fixada no commit upstream `f89d36765d0e2acf028aea2e5a82481036c13052`. A revisão é estática; nenhum código, teste, build ou tráfego foi executado.

## Rastreamento

1. P205 mostra a condição de entrada: em `usize` de 32 bits, a diferença `2^32 + 1` pode truncar para 1 após a janela ter avançado, fazendo o counter antigo passar novamente por `ReplayWindow::check`. O frame ainda precisa passar pela AEAD com a chave da sessão.
2. No caminho do decrypt worker, o worker faz AEAD e replay check; o plaintext retorna ao RX. `process_decrypt_fallback` só continua se o receiver index ainda pertence à sessão atual ou à sessão anterior em drain. O caso desta análise usa a sessão atual.
3. `process_authentic_fmp_plaintext` monta `Authentic` e chama `account_authentic` sem uma segunda checagem de replay. O caminho inline também termina na mesma rotina. `account_authentic` recebe o endereço de origem observado no transporte, contabiliza o frame e atualiza `frame_touch`/`hear` antes de despachar a mensagem.
4. O contrato documentado de `ActivePeer::account` é que, com um único caminho, um frame autenticado acompanha o endereço de origem dentro do mesmo transporte. Um frame vindo de outro transporte, ou um link com múltiplos caminhos, não é movido por essa regra. Se o endereço muda, o caminho de produção emite `Transition::Roam` com o novo par e descarta o socket UDP conectado ao endereço antigo.
5. Mensagens de link são encaminhadas aos handlers; a única exceção explícita é `ReceiverReport` em sessão anterior. `SessionDatagram` ainda tem a camada FSP própria, fora da conclusão de efeitos de aplicação deste relatório.

Fontes fixadas: [janela de replay](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips-core/src/noise/replay.rs#L25-L84), [contorno do worker e accounting FMP](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/node/dataplane/encrypted.rs#L393-L618), [regra de roaming por caminho](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/peer/active.rs#L854-L905), [dispatch de mensagens](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/node/dataplane/dispatch.rs#L17-L88). Ver também [P205](A00-P205-FIPS-MASTER-REPLAY-WINDOW-32BIT-RECHECK-2026-12-13.md) e [P211](A00-P211-FIPS-REPLAY-WINDOW-32BIT-TEST-COVERAGE-REVIEW-2026-12-13.md).

## Impacto que o código sustenta

- Se o frame antigo for aceito e tiver header interno válido, a contabilização trata sua chegada atual como atividade do peer: atualiza estatísticas, `last_seen`/`frame_touch` e o estado de peer ouvido. Um frame `Heartbeat` também passa pelo mesmo accounting, embora seu handler não faça outra operação.
- Condicionalmente, em um link de caminho único, um replay recebido pelo mesmo transporte com endereço de origem alterado pode fazer a regra de roaming apontar o caminho de saída para esse endereço. O código trata o frame criptograficamente autêntico como prova de que o peer o produziu; não autentica o endereço IP de origem. O movimento exige a condição ARM32 da janela, uma sessão ainda aceita, um frame antigo válido, uma origem diferente no mesmo transporte e o estado de caminho descrito.

Esses são efeitos de estado do caminho FMP após a reaceitação; não são bypass de AEAD. O alias da janela só é alcançado depois de um counter autenticado suficientemente alto no mesmo epoch, com a sequência específica de counters de P205. O trigger default de rekey e a viabilidade dessa sequência com peers cooperativos não foram medidos nem demonstrados. Uma reexecução por observador de rede depende ainda de obter o frame antigo e conseguir entregar a cópia com a origem pretendida no mesmo transporte.

## Limites e decisão

- Não foi demonstrado efeito de negócio para `SessionDatagram`; o receiver FSP mantém uma segunda janela anti-replay. Outros handlers foram identificados estaticamente, mas não tiveram semântica de aplicação examinada aqui.
- Não houve teste ARM32, vetor, experimento, build ou tráfego. A conclusão é uma consequência condicional do código-fonte fixado, não evidência de exploração em deployment.
- P205 permanece pertinente; P211 permanece uma lacuna de cobertura. Nenhuma nota, dependência ou arquitetura mudou. Gate A00 segue PENDENTE e exige revisão humana.
