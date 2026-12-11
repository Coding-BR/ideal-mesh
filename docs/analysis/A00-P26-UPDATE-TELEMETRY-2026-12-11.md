# A00 P26 — atualização e telemetria

Data: 11/12/2026

Estado: leitura estática parcial dos commits primários. Escopo limitado aos caminhos de atualização e exportação/telemetria do pacote FIPS, do binário Freenet e da facade rust-libp2p nos SHAs P0. Não houve build, teste, execução de binário ou tráfego de rede. Nenhum candidato foi escolhido.

## Resumo comparativo

| Candidato / perfil | Atualização do runtime | Telemetria no perfil observado | Questão para A00 |
|---|---|---|---|
| FIPS 0.5.3 / Linux defaults | Não localizei verificador de release nem updater em `src` do pacote. Atualização via empacotamento/canal do SO não foi auditada. | `fipsctl stats metrics` consulta JSON de contadores pelo control socket; não localizei exporter remoto no código-fonte do daemon examinado. | Confirmar o fluxo de distribuição e a superfície total fora do pacote `src`; proteger a API local conforme P15. |
| Freenet 0.2.176 / Linux defaults | Build limpo de release verifica GitHub por padrão; há opt-out explícito. Um supervisor aplica atualização após saída do nó. A instalação confere manifest assinado e hashes. | Reporter de eventos ligado por padrão durante alpha, enviando para `http://telemetry.freenet.org:4318`. O tráfego desse endpoint é HTTP sem TLS no código observado. Pipeline OTel de métricas separado inicia desligado. | Requer decisão de privacidade/transporte, consentimento e dependência do GitHub antes de qualquer uso. |
| rust-libp2p 0.57.1 / sem defaults + `noise,quic` | A facade de biblioteca não contém atualização de binário; responsabilidade do aplicativo/distribuição. | `metrics` é feature opcional e ficou desativada neste perfil. O repositório contém crate/exemplos de métricas, mas isso não ativa envio remoto na facade selecionada. | O consumidor controla atualizações, coleta e exportação; precisa especificar defaults e política. |

## FIPS

O comando `fipsctl stats metrics` envia a consulta `show_metrics` ao control socket e recebe famílias de contadores como JSON. A implementação chama isso de habilitador para um exporter futuro; não é, por si só, um exporter HTTP/Prometheus. A busca estática em `src` pelo perfil de release não localizou cliente de atualização automática nem destino de telemetria remota. O resultado é negativo e limitado a esse escopo: não cobre scripts e repositórios de pacotes do SO, nem todos os artefatos de distribuição. O acesso aos contadores continua dentro da fronteira administrativa local já analisada em P15.

## Freenet

- Em build limpo de release, `auto_update_is_disabled` retorna falso por padrão; código com árvore de trabalho modificada e `--disable-auto-update` pulam a checagem. O help descreve o opt-out como exceção para deployments que gerem releases próprios.
- A checagem consulta `https://github.com/freenet/freenet-core/releases/latest` com `User-Agent: freenet-updater`. O cliente lê o redirect para detectar a tag, usa HTTPS e restringe redirects. O GitHub passa a receber ao menos o IP de saída, agente e horário da consulta; a versão corrente é comparada localmente. O código diz que a indisponibilidade da checagem falha aberta para manter o nó atual.
- Se há release aplicável, o nó prepara a atualização e sinaliza o supervisor para aplicar o novo binário e reiniciar. O updater exige `SHA256SUMS.txt.sigset`, verifica a assinatura do manifest contra as chaves de release embutidas e usa os checksums dos assets; ausências e falhas da assinatura recusam a instalação. Isto comprova mecanismos presentes no caminho lido, não a revisão integral de custódia/rotação das chaves, proveniência do build ou recuperação de toda falha de update.
- A configuração do reporter principal define `telemetry-enabled = true` e explica que envia temporização de operações e topologia de rede. O endpoint default é `http://telemetry.freenet.org:4318`. O módulo informa que ainda usa HTTP porque TLS não está configurado no collector. O envelope observado inclui timestamp, `peer_id`, `transaction_id`, tipo e dados do evento; `peer_id` é representado como chave pública e endereço atual/fallback. A ajuda da configuração declara que conteúdo de contrato não é enviado, mas os produtores e os campos dinâmicos de `event_data` não foram inventariados completamente nesta revisão. Assim, não se conclui que esse seja o limite total dos dados transmitidos.
- Há um segundo pipeline OTel para métricas, independente e desligado por padrão. Quando habilitado, aceita endpoints do operador/ambiente; a política de credenciais desse exporter tem guardas próprios e não altera o reporter principal. Não presumir que desligar um pipeline desligue o outro.

## rust-libp2p

A crate `libp2p` é uma biblioteca; a busca no escopo da facade não encontrou verificação de versão ou auto-update de executável. As features `metrics`/`libp2p-metrics` são opcionais. `--no-default-features --features noise,quic` não as habilita, e `libp2p-metrics` não aparece na árvore P25 desse perfil. O workspace tem instrumentação e exemplos de observabilidade, inclusive OTLP, mas eles não provam envio remoto pelo perfil de produção. Quem integra a biblioteca define registries, exposição/exportação e atualização segura.

## Evidência fixada

As referências abaixo apontam aos SHAs já fixados em P0:

- FIPS `f4a5b4a8e61e340e6be7551608109a5c399f8353`: [`show_metrics`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/control/queries.rs#L2479) e [`fipsctl stats metrics`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fipsctl.rs#L653).
- Freenet `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`: [telemetry endpoint/default](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/config.rs#L5253), [separate OTel opt-in](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/config.rs#L5454) / [exporter initialization](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/otel.rs#L795), [event envelope](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L976) and [peer attribution](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L68), [HTTP transport note](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L22), [GitHub release probe](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/bin/commands/auto_update.rs#L436), [updater manifest verification](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/bin/commands/update.rs#L1333).
- rust-libp2p `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`: [`metrics` feature](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/libp2p/Cargo.toml#L70) and optional crate declaration ([manifest](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/libp2p/Cargo.toml#L109)).

## Consequências e lacunas

O default Freenet cria tráfego externo de update e telemetria; o segundo envio é por HTTP e carrega identificador de peer que associa chave pública e endereço. Isso demanda decisão explícita de privacidade, consentimento, TLS e configuração antes de considerar o componente para Ideal Mesh. A checagem GitHub também é uma dependência operacional de atualização, embora o nó possa seguir executando sem resposta durante a consulta. FIPS e rust-libp2p deixam a atualização no distribuidor/aplicativo e não fornecem evidência de política de update de produto.

Não se avaliou todo `event_data`, logs/arquivos, metadados de transporte do OTel, comportamento de produção por plataforma, inventário de chaves de assinatura, rede real ou scripts de empacotamento. Testes do upstream não foram executados. Matriz segue N/D, sem parecer de privacidade/licença, pontuação, adoção ou alteração arquitetural. A00 continua PENDENTE.
