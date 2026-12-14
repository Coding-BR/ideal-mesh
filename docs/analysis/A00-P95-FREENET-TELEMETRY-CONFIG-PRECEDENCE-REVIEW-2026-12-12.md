# A00 P95 — precedência da configuração de telemetria no Freenet

## Escopo

Leitura estática de `freenet-core` `v0.2.176`, commit `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`, limitada à precedência da opção principal de telemetria entre CLI, variável de ambiente e arquivo de configuração. Nenhum código upstream foi executado; não houve build, teste, tráfego de rede ou alteração no Ideal Mesh.

## Achado

- `TelemetryArgs.enabled` é um `bool` com valor padrão `true`, ligado à variável `FREENET_TELEMETRY_ENABLED` ([config.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/config.rs#L5271-L5285)). Como o campo não guarda se o valor veio de uma escolha explícita ou do default, o merge não consegue distinguir essas situações.
- O comentário de `ConfigArgs::build` diz que argumentos CLI precedem o arquivo, mas o merge só força `false` quando a configuração carregada tem telemetria desativada ([config.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/config.rs#L1424-L1429)). Assim, arquivo `false` impede que `--telemetry-enabled=true` ou `FREENET_TELEMETRY_ENABLED=true` reative a opção nessa execução. No sentido inverso, um `false` recebido pela CLI/env permanece `false` quando o arquivo está `true`.
- O valor resultante é copiado para a configuração resolvida ([config.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/config.rs#L2081-L2088)); o reporter principal retorna sem ser criado quando essa configuração está desativada ([telemetry.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L1156-L1185)).
- O caminho de OpenTelemetry é separado e modela seu campo com `Option<bool>` e merge por presença ([config.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/config.rs#L1453-L1457), [config.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/config.rs#L5465-L5483)). A busca estática em `config.rs` não localizou teste equivalente para a precedência da opção principal; testes existentes cobrem casos do pipeline OTel ([config.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/config.rs#L11038-L11067)). Nenhum teste foi executado.

## Impacto e limites

A assimetria torna `false` uma escolha conservadora que prevalece entre as fontes: o achado não demonstra coleta após opt-out. Porém, uma opção de arquivo persistida em `false` também não pode ser sobreposta por `true` explícito via CLI/env; para reativar, é necessário mudar o arquivo. Isso diverge do comentário de precedência e pode surpreender automação ou operadores. Não foi avaliado o conjunto completo de produtores/campos, já delimitado como pendente em P89.

## Aplicação ao Ideal Mesh

Para telemetria do Ideal Mesh, manter o default desligado e representar valores explícitos separadamente do default (por exemplo, `Option<bool>`), com ordem documentada entre arquivo, ambiente e CLI. Cobrir com testes de tabela as combinações `true`/`false` explícitas em cada fonte e a ausência de valor. Isso é recomendação de revisão, não implementação ou mudança arquitetural aprovada.

P95 não altera notas, seleção, requisitos ou snapshots. A matriz continua N/D e o gate A00 permanece PENDENTE.

**Recheck de versão:** P95 examina somente `v0.2.176`. [P262](A00-P262-FREENET-TELEMETRY-OPT-OUT-PRECEDENCE-RECHECK-2026-12-13.md) confirma que o PR #6785 corrige a precedência no release `v0.2.177` e no `main` consultado em P252; o default principal continua ligado. O achado histórico permanece aplicável ao SHA descrito acima.
