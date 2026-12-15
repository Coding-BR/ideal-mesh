# A00 P386 — fixture integrada do overflow TX no Node FIPS v0.5.3

Data: 14/12/2026. Desenho de validação para P292-FIP-03; leitura estática apenas, sem teste, build ou tráfego executado.

## Objetivo e aceite

Fechar o desenho integrado iniciado em P385: a reserva terminal de nonce FMP falha no Node antes de enfileirar cifra ou enviar datagrama. Aceite: escolher uma fixture existente que percorra o worker UDP real, distinguir sucesso em `u64::MAX - 1` de recusa em `u64::MAX`, e observar erro, estado e saída de rede.

## Revisão fixada e método

FIPS v0.5.3, commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`. Rastreamento estático de `Node::send_encrypted_link_message`, da reserva em `NoiseSession`, do despacho `FmpSendJob` e da fixture `node/tests/connected_udp.rs`. Também comparado com o caminho de dados FSP+FMP para separar os counters envolvidos. Nenhum código upstream foi alterado ou executado.

## Evidências e fixture proposta

1. **O método Node já tem o retorno observável.** `send_encrypted_link_message` usa o NoiseSession do peer e, no ramo Unix com worker UDP, `take_send_counter` retorna `SendFailed` por `?` antes da construção do `FmpSendJob`, do `workers.dispatch` e das estatísticas de envio do peer. A rota de cifra inline também retorna erro antes de `send_nowait`. [Método e ordem do ramo worker](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/mod.rs#L3883-L4024).

2. **A suíte já possui uma fixture adequada em loopback.** `peer_behind_the_encrypt_workers` promove um peer, inicia `UdpTransport` em `127.0.0.1:0`, adiciona um `EncryptWorkerPool` e devolve um socket UDP simples do lado remoto. O teste vizinho envia `[0x51]` e recebe o datagrama do caminho worker. A extensão natural é um segundo teste na mesma `node/tests/connected_udp.rs`, sem criar um harness de transporte novo. [Fixture e teste de envio existentes](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/connected_udp.rs#L300-L410).

3. **A fixture Node precisa de um setter restrito a testes.** O teste em `node/tests` não pode acessar `NoiseSession.send_cipher`, privado a `noise::session`. P385 permite semear dentro do próprio módulo Noise; para este teste integrado, o incremento mínimo é um método `#[cfg(test)] pub(crate)` em `NoiseSession` que atribui o counter TX. O método não existe em build normal e não publica o campo. [Privacidade e guard da sessão](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/session.rs#L18-L47) · [guard de reserva](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/noise/session.rs#L183-L197).

4. **Sequência futura e evidência esperada.** Com apenas chaves sintéticas da fixture, semear a sessão do peer em `u64::MAX - 1`. Enviar heartbeat de link `[0x51]`; exigir `Ok(())`, receber um datagrama e aguardar `UdpStats.packets_sent == 1`. Confirmar `send_nonce() == u64::MAX`. Enviar o mesmo heartbeat novamente; exigir `NodeError::SendFailed` cuja razão identifica falha na reserva por `nonce overflow`; exigir counter ainda em `u64::MAX`, `UdpStats.packets_sent/bytes_sent` inalteradas e nenhum segundo datagrama dentro do timeout. O caminho fonte mostra que `dispatch` não é alcançado após a falha. Usar o socket real do helper e limitar o teste a Linux/Unix com worker/UDP ativos; sem laço Node autônomo, outros pacotes não devem contaminar a contagem. Não instrumentar a fila só para inferir dispatch se a posição do `?` e a ausência de datagrama já forem verificáveis.

## Limite de escopo: envio de dados FSP

O teste acima chama diretamente o caminho FMP de link e isola o guard de TX terminal sem reservar counter FSP. No caminho `send_session_data` pipelined, o Node reserva primeiro o counter da sessão FSP e depois o counter do peer FMP. Se a reserva FMP falhar, a chamada retorna erro antes do despacho, mas o counter FSP já avançou. Esse gap local sem pacote deve ser documentado como expectativa de uma fixture FSP separada; não deve ser confundido com wrap nem com falha do guard FMP. [Ordem das reservas FSP/FMP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/session.rs#L3289-L3342).

## Conclusão e limites

O comportamento observável de recusa antes de dispatch é testável com peças já existentes. Para transformar o desenho em teste upstream, faltam um setter `cfg(test)` de counter para a camada Node e a nova fixture de fronteira; nenhum patch foi aplicado ao candidato. A execução requer bancada P35 aceita e revisão das mudanças upstream. Este desenho não fecha ARM32, replay autenticado, retries sem cutover ou a validação integral de P292-FIP-03. Gate A00 e P35 permanecem pendentes; notas N/D e sem seleção.
