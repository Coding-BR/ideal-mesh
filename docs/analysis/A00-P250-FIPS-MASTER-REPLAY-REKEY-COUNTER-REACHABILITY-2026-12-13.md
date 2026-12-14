# A00 P250 — alcance do counter de replay e limites de rekey no FIPS `master`

Data: 13/12/2026.

## Objetivo e escopo

Qualificar a ressalva de P249 sobre a viabilidade de counters altos no mesmo epoch. A branch upstream `master` foi consultada em `10c95bf451af0ee4115f55a8a126242eec0b91aa`; o SHA foi confirmado por `git ls-remote` durante esta revisão. O trabalho é uma leitura estática de fontes públicas fixadas, sem executar código upstream, build, teste ou tráfego.

## Rastreamento

1. `ReplayWindow::check` calcula `diff = highest - counter` e converte o valor a `usize` antes de comparar com `REPLAY_WINDOW_SIZE`. `accept` repete a conversão para `diff` e `shift`. Em ARM32, um `diff` de `2^32 + 1` pode virar 1 antes do teste de limite e atingir o bit correspondente ao counter antigo. A condição e os efeitos permanecem os registrados por P205/P249. [Fonte fixada: replay.rs, linhas 34–90](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/noise/replay.rs#L34-L90).
2. Os defaults FMP definem `messages = 1 << 16` (65.536 frames), `after = 120s`, `soft = 1 << 62` e `hard = u64::MAX - (1 << 20) + 1`. FSP herda esses valores. [Fonte fixada: params.rs, linhas 120–150](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/proto/rekey/params.rs#L120-L150).
3. `start_kind` usa o tempo, `messages`, `soft` ou `due` para iniciar uma tentativa quando o ciclo está `Idle` e as demais condições permitem. Portanto, `messages` é um gatilho de tentativa, não um teto de counters enviados. [Fonte fixada: machine.rs, linhas 2814–2846](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/proto/rekey/machine.rs#L2814-L2846).
4. `seal` continua selecionando a sessão atual em `Idle`, `Init`, `PendI` e `PendR`; reserva counter até `hard` e não recusa por ter cruzado `messages` ou `soft`. Assim, falha ou atraso do cutover não cria, por si só, um limite que impeça a sessão atual de ultrapassar `2^32`. Isso é alcance permitido pelo caminho estático, não demonstração de uma sequência operacional em deployment. [Fonte fixada: machine.rs, linhas 2925–2950](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips-core/src/proto/rekey/machine.rs#L2925-L2950).
5. No mesmo SHA atual, o fallback do worker declara que AEAD e replay check já ocorreram; se o índice ainda pertence à sessão atual ou anterior, o plaintext segue para `process_authentic_fmp_plaintext` e `account_authentic`. A regra de `ActivePeer::account` continua limitando o roaming de caminho único ao endereço de origem dentro do transporte do caminho. Isso confirma que o downstream de P249 também está presente no pin atual, sujeito às condições já descritas ali. [Fallback](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/dataplane/encrypted.rs#L642-L723) · [accounting FMP](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/node/dataplane/encrypted.rs#L419-L640) · [regra de caminho](https://github.com/jmcorgan/fips/blob/10c95bf451af0ee4115f55a8a126242eec0b91aa/crates/fips/src/peer/active.rs#L904-L955).

## Qualificação do risco

O gatilho default de 65.536 frames não exclui a condição de counter necessária ao alias ARM32: `seal` ainda permite tráfego no epoch atual enquanto uma tentativa de rekey está em andamento, e a recusa explícita só ocorre em `hard`. Para alcançar a diferença `2^32 + 1`, o peer autenticado precisa avançar o counter no mesmo epoch e um cutover não pode ocorrer antes desse avanço. A origem externa ainda precisa de um frame antigo válido e, para o efeito de roaming de P249, entregar a cópia com origem diferente pelo mesmo transporte.

Essa conclusão revisa a frase de P249 sobre a sequência não demonstrada: o source não a bloqueia no limite de 65.536, mas sua viabilidade temporal/operacional continua não medida. Não foi demonstrada exploração por terceiro, bypass de AEAD, alteração de estado de aplicação ou tráfego real. O efeito de roaming continua condicional ao mesmo epoch aceito, frame autêntico reaceito, caminho único e endereço de origem observado.

## Limites e continuidade

- Nenhum teste ARM32, teste dinâmico, build, benchmark, sessão de longa duração ou cenário de falha de rekey foi executado.
- P205 continua sendo a evidência do alias; P211 continua registrando a lacuna de regressão; P249 documenta o accounting downstream e seus limites. Este relatório qualifica apenas o papel real dos gatilhos/limites default de envio no alcance da condição.
- Recomenda-se, após autorização de revisão humana do Gate A00, uma regressão em ambiente `usize` de 32 bits cobrindo `diff = 2^32 + 1` e uma revisão de política para impedir o avanço prolongado no epoch quando a tentativa de rekey não conclui.
- Nenhuma dependência ou arquitetura do Ideal Mesh foi selecionada/alterada. Gate A00 permanece PENDENTE.
