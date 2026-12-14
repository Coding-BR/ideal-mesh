# A00 P262 — recheck da precedência do opt-out de telemetria no Freenet

Data: 13/12/2026. Estado: o achado P95 vale para `v0.2.176`; a correção de precedência entrou em `v0.2.177` e no `main` consultado em P252. A telemetria principal continua ligada por padrão. Nenhuma nota ou seleção muda; Gate A00 permanece PENDENTE.

## Objetivo e escopo

Verificar o alcance atual de P95, que examinou somente `v0.2.176` (`b1676a8b...`), depois do PR upstream #6785. O escopo é a resolução da opção principal `telemetry-enabled` no release-base da ficha Freenet (`v0.2.177`) e no `main` de P252 (`50ebd687...`), incluindo a interação específica de `freenet local` introduzida pelo isolamento de config #6779. Não foi avaliado todo o inventário de telemetria nem o deployment do collector.

## Identidade dos pins

- O PR [#6785](https://github.com/freenet/freenet-core/pull/6785) foi mergeado em 11/12/2026 no commit `ff2e9862c8b17e701c429afb0245f0d1675ec726`.
- A ref pública `v0.2.177` é anotada: o objeto de tag `2e87dea87adbaba234f5c6a9ea64199a98fd69ad` aponta ao commit `725d894a545d5c80abed12f53253413d800f336f`. O nome do objeto de tag, portanto, não substituiu o SHA de commit registrado em P252. ([objeto de tag](https://api.github.com/repos/freenet/freenet-core/git/tags/2e87dea87adbaba234f5c6a9ea64199a98fd69ad), [commit do release](https://github.com/freenet/freenet-core/commit/725d894a545d5c80abed12f53253413d800f336f))
- Em 13/12/2026, `git ls-remote` confirmou `main` em `50ebd687ca3ef9cf9075032af3328b58d05c49bf`. A API GitHub confirmou que o merge #6785 é ancestral tanto do commit do release quanto desse `main` ([comparação até o release](https://github.com/freenet/freenet-core/compare/ff2e9862c8b17e701c429afb0245f0d1675ec726...725d894a545d5c80abed12f53253413d800f336f), [comparação até `main`](https://github.com/freenet/freenet-core/compare/ff2e9862c8b17e701c429afb0245f0d1675ec726...50ebd687ca3ef9cf9075032af3328b58d05c49bf)).

## Resultado estático

Nos dois commits fixados, `TelemetryArgs.enabled` conserva a distinção de valor ausente com `Option<bool>`. `resolve_telemetry_enabled(chosen, file, default)` seleciona `chosen.or(file).unwrap_or(default)`: um valor explícito vindo de CLI/env precede o arquivo; sem ele, usa o arquivo e depois o default. O `freenet` binário passa a opção extraída de CLI/env para os caminhos `network` e `local`. O `default_telemetry_enabled()` retorna `true` em ambos. ([config do release](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/config.rs#L5739-L5760), [CLI do release](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/bin/freenet.rs#L2471-L2483), [config de `main`](https://github.com/freenet/freenet-core/blob/50ebd687ca3ef9cf9075032af3328b58d05c49bf/crates/core/src/config.rs#L5739-L5760))

Em `v0.2.177` e no `main` consultado, uma configuração persistida em `false` continua salva quando CLI/env fornece `true`; o `true` vale naquela execução, sem apagar o opt-out salvo. A descrição de #6785 também registra esse comportamento e explica que o default permaneceu ligado.

O modo `local` tem regra adicional de #6779. Se não há valor explícito em CLI/env e o config compartilhado contém `telemetry-enabled = false`, o build reimpõe `false` em cada inicialização local, mesmo quando há um config próprio. CLI/env explícito pode decidir aquela execução. Essa regra está presente nos dois commits consultados. ([implementação no release](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/config.rs#L2314-L2323), [implementação em `main`](https://github.com/freenet/freenet-core/blob/50ebd687ca3ef9cf9075032af3328b58d05c49bf/crates/core/src/config.rs#L2314-L2323))

## Efeito sobre P95 e limites

P95 continua correto para `v0.2.176`, mas não descreve a precedência do reporter principal em `v0.2.177` ou no `main` de P252. O PR #6785 corrige a falha de distinguir default de escolha explícita e permite `--telemetry-enabled=false`. O default não foi desligado: o reporter principal ainda parte de `true`, a menos que o operador o desative.

Os problemas separados das flags opcionais de probes externos P99/P100 e a condição de parse/opt-out P179 permanecem fora deste recheck. A presença de testes-fonte e os resultados descritos no corpo de #6785 não foram executados nem validados por esta auditoria.

Sem mudança de dependência, requisitos, nota, seleção, ADR, arquitetura ou snapshot. Foi feita leitura estática do metadata/API GitHub e dos arquivos de fonte nos dois commits; nenhum build, teste, script ou código de candidato foi executado. Gate A00 permanece PENDENTE.
