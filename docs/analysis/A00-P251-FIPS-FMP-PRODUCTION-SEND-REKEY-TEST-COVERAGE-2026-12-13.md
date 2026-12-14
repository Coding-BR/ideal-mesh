# A00 P251 — envio FMP de produção durante rekey e cobertura da replay window

Data: 13/12/2026.

## Objetivo e escopo

Fechar a lacuna entre a API `Rekey::seal` analisada em P250 e o caminho de envio do FIPS `master`. Repositório upstream clonado apenas para leitura, com `HEAD` conferido em `10c95bf451af0ee4115f55a8a126242eec0b91aa`, igual ao `master` reportado por `git ls-remote`. Nenhum script, build, teste ou tráfego foi executado.

## Caminho de envio

1. `Node::send_frame` valida peer, índice, transporte, endereço e existência de sessão. Não consulta `CycleView` ou `rekey_in_progress` para impedir envio em `Init`, `PendI` ou `PendR`.
2. No caminho Unix/UDP com encrypt worker, o próprio `send_frame` chama `peer.seal()` para reservar o counter e só depois despacha o job de cifragem. No caminho inline, chama o mesmo método. A camada `ActivePeer::seal` delega diretamente para `LinkRekey::seal`; portanto, a permissão observada no core é usada pelos dois caminhos de produção.
3. `Rekey::seal` escolhe a sessão atual nesses ciclos e executa `session.reserve()` até alcançar `hard`. O worker não elimina o counter reservado e o envia na fila, ou usa o mesmo counter no fallback inline se o worker estiver indisponível.
4. A rotina de encaminhamento de `SessionDatagram` chama `send_encrypted_link_message_with_ce`, que chega a esse mesmo `send_frame`; o caminho de tráfego transitado também usa o contador da sessão FMP atual.

Fontes fixadas: [`Node::send_frame`, seleção da sessão e gate](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/mod.rs#L4727-L4800), [reserva antes do worker e caminho inline](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/mod.rs#L4854-L4968), [delegação `ActivePeer::seal`](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/peer/active.rs#L691-L695), [reserva na máquina](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/proto/rekey/machine.rs#L2925-L2950), [forward de datagramas](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/dataplane/forwarding.rs#L138-L164).

## Cobertura estática dos testes

No SHA atual, os testes-fonte cobrem counters básicos e sequenciais, salto de `REPLAY_WINDOW_SIZE + 100`, limites da janela, counters máximos e estado fora da janela. Não há vetor que configure `highest - counter = 2^32 + 1`. O workflow tem um cross-check `armv7` que roda Clippy da biblioteca, enquanto o comando de testes do core não seleciona alvo 32-bit; portanto a configuração examinada não executa essa suíte em ARM32. Isso confirma no pin atual a lacuna de regressão registrada por P211; a leitura não prova o resultado de nenhuma execução de CI.

Fontes: [testes da replay window](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/noise/tests/mod.rs#L357-L538) · [workflow armv7 e comando Clippy](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/.github/workflows/ci.yml#L395-L435) · [comando de testes do core sem alvo 32-bit](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/.github/workflows/ci.yml#L758-L772).

## Conclusão e limites

P251 confirma estaticamente que a condição descrita em P250 não fica restrita a uma API interna: o envio FMP normal reserva counters na sessão atual mesmo enquanto o ciclo de rekey está pendente. Assim, se o peer continua encaminhando tráfego e o cutover não ocorre, o caminho de produção não impõe o limite de 65.536 como teto de envio. Ainda não foram medidas a duração de uma sessão sem cutover, a cadência/retries de rekey em um deployment, ou a viabilidade da sequência de counters e replay por rede.

Não houve exploração, bypass de AEAD, alteração de código upstream, teste ARM32, build ou tráfego. P205/P211 continuam pertinentes; P249 documenta os efeitos downstream e P250 a semântica do limite. Recomenda-se cobrir o vetor exato de diferença `2^32 + 1` em teste executado sob `usize` de 32 bits e revisar política de envio quando o rekey não conclui. Gate A00 segue PENDENTE; sem mudança de dependência, arquitetura, ADR ou snapshot do Ideal Mesh.
