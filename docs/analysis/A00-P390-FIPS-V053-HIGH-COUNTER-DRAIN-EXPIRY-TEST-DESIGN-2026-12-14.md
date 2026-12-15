# A00 P390 — counter RX alto autenticado ao expirar drain FMP no FIPS v0.5.3

Data: 14/12/2026. Rechecagem estática de P292-FIP-04 no source FIPS v0.5.3 fixado em `f4a5b4a8e61e340e6be7551608109a5c399f8353`. Nenhum teste, build ou tráfego foi executado.

## Fixture de expiração já existente

`node/tests/stored_msg2.rs::after_cycle` cria um par Node, executa um rekey por cutover ou adoção e deixa ambos os lados drenando a sessão substituída. O helper pode backdate da sessão e do drain. `peer_rekeys` envelhece o drain de A para 12 s, chama `check_rekey` e obtém a próxima msg1. O teste `a_peers_rekey_msg1_12_s_after_our_last_cutover_on_a_link_older_than_30_s_is_answered_adopted_and_leaks_no_index` repete o caminho para quatro combinações de cutover/adoção e dialer. Ao tratar msg1 em B, `answered_and_adopted` verifica que o drain expirado foi removido, o índice antigo não está mais mapeado, o pending responder é adotado e o primeiro frame novo de A é decifrado. [Helpers e ciclo](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/stored_msg2.rs#L702-L810) · [Teste de 12 s](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/stored_msg2.rs#L903-L920) · [Adoção e limpeza do índice](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/stored_msg2.rs#L831-L888).

O drain FMP tem janela de 10 s. `complete_drain` remove `previous_session`, limpa o timestamp do drain e devolve o índice anterior para a limpeza do mapa/allocator. O accessor `previous_session()` permite observar a sessão anterior antes da expiração. Esse caminho é `ActivePeer`/FMP; não deve ser confundido com o drain de `SessionEntry`/FSP. [Janela FMP e ação de limpeza](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/rekey.rs#L23-L32) · [Acesso e expiração da sessão anterior](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/peer/active.rs#L1195-L1204) · [Conclusão do drain](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/peer/active.rs#L1457-L1478).

Essa fixture comprova estaticamente a sequência de expiração, próxima msg1, adoção e liberação do índice. Ela não semeia nem observa um counter RX alto autenticado; portanto, ainda não mostra se H permanece isolado na sessão que expira nem se o handshake seguinte aceita estado RX novo.

## Extensão proposta para P292-FIP-04

Adicionar um caso irmão ou parametrizar o setup de `stored_msg2.rs`, para semear o tráfego antes do primeiro cutover sem alterar as asserções existentes:

1. A envia a B um heartbeat válido de counter L; guardar o `ReceivedPacket` e registrar o L efetivamente enviado. Pelo seam `#[cfg(test)]` proposto em P387, semear o TX de A em `H = L + REPLAY_WINDOW_SIZE` (2048 neste release), enviar outro heartbeat legítimo e confirmar que B aceitou H e que sua janela RX corrente registra H. O setter de teste ainda é uma alteração futura; não existe aqui no source pinado. [P387](A00-P387-FIPS-V053-NODE-TEST-SESSION-ACCESS-RECHECK-2026-12-14.md) · [Sequência de counter autenticado](A00-P388-FIPS-V053-AUTHENTICATED-HIGH-COUNTER-REKEY-FIXTURE-DESIGN-2026-12-14.md).
2. Executar o primeiro rekey/cutover da fixture. Em B, confirmar H na `previous_session`; reentregar L durante o drain e exigir recusa, mantendo H na sessão anterior e sem alterar a sessão corrente.
3. Reutilizar o caminho atual: backdate do drain para 12 s, `check_rekey` em A, msg1 em B. Antes da resposta/adopção, exigir que B não tenha mais a sessão que guardava H e que o índice antigo `p0` esteja livre. Isso observa o descarte do replay state junto com o drain, em vez de inferi-lo apenas pela idade.
4. Completar o handshake como em `answered_and_adopted`; exigir que o heartbeat da sessão nova seja aceito por B com highest RX abaixo de H. Se o harness puder reenviar L com o índice antigo após a expiração, confirmar que ele não alcança nem altera a sessão nova. A comprovação principal continua sendo a sessão nova aceitar seu primeiro frame, não somente comparar um highest inicial que também poderia representar janela vazia.

O caso pode começar com `LastCycle::OurCutover` e depois cobrir também `OurAdoption` e os dois papéis de dialer, seguindo as quatro linhas de `cycle_cases`. A semente artificial torna a regressão determinística; não mede frequência natural de H nem impacto operacional. O caso de AEAD inválida em H permanece coberto separadamente pelo desenho P388.

## Limites

P390 identifica uma fixture de expiração já existente e define como combiná-la com o counter RX alto de P388. É desenho estático, não prova de cobertura executada nem de correção. Não altera código candidato, seleção, notas ou snapshots de arquitetura; Gate A00, bancada P35, implementação do setter e execução permanecem pendentes.
