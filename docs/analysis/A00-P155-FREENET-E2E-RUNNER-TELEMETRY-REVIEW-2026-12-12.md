# A00 P155 — telemetria Freenet nos runners do E2E

- **Data:** 12/12/2026
- **Alvo fixado:** `freenet/freenet-core` `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`.
- **Objetivo:** verificar se os nós iniciados pelo E2E de instalação desativam a telemetria remota padrão.
- **Escopo:** leitura estática do workflow, configuração, reporter e ponto de registro de eventos dessa tag. O histórico de cobertura pós-release está em [P154](A00-P154-FREENET-E2E-RELEASE-COVERAGE-2026-12-12.md); payloads já revisados estão em [P89](A00-P89-FREENET-TELEMETRY-PAYLOAD-REVIEW-2026-12-11.md), [P96](A00-P96-FREENET-RESOURCE-TELEMETRY-REVIEW-2026-12-12.md) e [P97](A00-P97-FREENET-PER-CONTRACT-TELEMETRY-REVIEW-2026-12-12.md).

## Resultado

O E2E inicia nós Freenet reais nas máquinas hospedadas pelo GitHub. No macOS, cria um `FRESH_HOME` e executa `network --disable-auto-update`; no Windows, cria diretórios `fresh-data`/`fresh-config` e passa `network`, os diretórios e `--disable-auto-update`. Os comandos não incluem `--id`, `--telemetry-enabled=false` ou equivalente. A busca no workflow fixado não encontrou `FREENET_TELEMETRY_ENABLED` nem outro override de telemetria. O `--disable-auto-update` desativa apenas a atualização automática.

Na `v0.2.177`, um arquivo de configuração novo resolve telemetria como `true`; o endpoint padrão é `http://telemetry.freenet.org:4318`. O código marca ambiente de teste a partir de `--id`. O reporter é suprimido quando telemetria está desligada, quando esse marcador de teste está ativo ou quando o próprio processo é build/harness de `cargo test`. O E2E baixa e inicia o executável da release como subprocesso; ele não é um processo de teste Cargo e os comandos não passam `--id`. Portanto, esses guardas não desativam a telemetria nesses nós. O código do nó registra o reporter no fluxo de eventos quando `TelemetryReporter::new` retorna um reporter.

### Conclusão limitada

**O workflow está configurado para iniciar seus nós E2E com o reporter remoto habilitado por padrão.** A fonte v0.2.177 atribui `peer_id` local aos eventos e ainda reconhece tipos como `resource_utilization`, `broadcast_payload_mix` e `outbound_message_mix`. Isso cria exposição potencial do identificador e das métricas/atividade do nó ao collector via HTTP. P96/P97 detalham schemas revisados no commit anterior `b1676a8`; P155 confirma a presença desses tipos na v0.2.177, mas não re-audita todos os campos após a mudança de versão.

Esta é uma conclusão estática sobre configuração e elegibilidade de envio. Nenhum workflow foi disparado; não observamos conexão, evento ou payload transmitido e não afirmamos que houve coleta em alguma execução histórica. A quantidade de eventos efetivamente emitidos depende do caminho de inicialização, da duração e da conectividade. A análise não acessou dados do collector.

## Ação recomendada para o workflow

Passar `FREENET_TELEMETRY_ENABLED=false` somente aos processos `freenet network` iniciados pelo E2E, em ambas as plataformas. A variável é aceita na versão fixada e o opt-out via ambiente também é compatível com releases anteriores citadas no fluxo. Se a telemetria for necessária como parte de um teste, apontar para um collector descartável sob controle do próprio teste, sem enviar dados ao collector de produção.

## Referências upstream

- [Workflow E2E `v0.2.177`](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/.github/workflows/install-e2e.yml#L251-L316) — home novo e boot macOS.
- [Inicialização Windows](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/.github/workflows/install-e2e.yml#L741-L760) — diretórios novos e argumentos de `network`.
- [Default do endpoint e do opt-in/out](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/config.rs#L5617-L5617) e [default `true`](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/config.rs#L5634-L5668), [resolução do default](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/config.rs#L5742-L5753).
- [`--id` define o marcador de ambiente de teste](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/config.rs#L2183-L2186).
- [Guardas de supressão do reporter](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/tracing/telemetry.rs#L1186-L1200) e [criação do worker](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/tracing/telemetry.rs#L1214-L1295).
- [Registro do reporter no fluxo do nó](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/node.rs#L1242-L1252).

## Limites e verificação

- **Interfaces/arquitetura Ideal Mesh:** nenhuma alteração; sem mudança de ADR ou snapshot.
- **Verificação executada:** consulta read-only à API GitHub para fixar tag, commit e blobs; leitura estática das fontes `v0.2.177`.
- **Não executado:** workflow, nó, instalador, teste, build ou requisição ao collector.
- **Estado A00:** pendente; este achado não aprova a adoção do Freenet.
