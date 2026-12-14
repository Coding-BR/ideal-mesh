# A00 P316 — pin do Nextest e reprodutibilidade P35

Data: 14/12/2026. **Leitura estática de workflows e configuração dos pins; nenhum instalador ou teste foi executado.**

## Objetivo, escopo, riscos e aceite

- **Objetivo:** determinar se as suites Nextest de P292 fixam o executável e as regras de execução necessárias para reproduzi-las em P35 offline.
- **Escopo:** CI e `.config/nextest.toml` dos pins FIPS `v0.5.3` e Freenet `v0.2.177`; host/alvo Linux x86_64 da primeira rodada.
- **Risco:** obter o mesmo grafo Cargo e ainda rodar outra versão do Nextest, com diferenças de seleção, filtros, retries ou timeout; a action pode depender de download fora do cache offline.
- **Aceite:** separar o pin da action, versão/hash do binário e configuração Nextest no recibo P35, sem afirmar suite executada.

## Evidência nos pins

| Pin | Instalação CI | Execução/configuração | Estado do pin da ferramenta |
|---|---|---|---|
| FIPS `v0.5.3` | `taiki-e/install-action` referenciada por SHA; `tool: nextest`, sem versão declarada na chamada. | `cargo nextest run --all --profile ci`; `.config/nextest.toml` configura JUnit, `retries = 2` e grupo `node-synthetic`. Em seguida, a CI roda `testing/check-nextest-flaky.sh` no JUnit para sinalizar testes que só passaram após retry. | O commit da action está fixado; o YAML consultado não fixa versão nem checksum do executável Nextest. O resultado efetivo da instalação não está no código do pin. |
| Freenet `v0.2.177` | `taiki-e/install-action@v2`, `tool: cargo-nextest`, `fallback: none`, sem versão explícita. A referência `v2` é tag, não SHA no workflow. | Nextest `--workspace`, com exclusão/features/filtros P292, usa `[profile.ci]` com `retries = 2`, `fail-fast = false`, `slow-timeout`, overrides por teste e grupos serializados. | O YAML não fixa commit da action nem versão/hash do binário Nextest. O conjunto de timeouts/retries em `.config/nextest.toml` é parte do perfil; não pode ser substituído pelos defaults de outra versão. |

Fontes fixadas: [FIPS workflow](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/ci.yml), [FIPS Nextest config](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.config/nextest.toml), [Freenet workflow](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/.github/workflows/ci.yml) e [Freenet Nextest config](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/.config/nextest.toml). O perfil de suites e seus filtros permanecem em [P292](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md).

## Requisito para P35

Nextest é instalado como ferramenta separada do grafo de crates da aplicação. P217/P218 e P314/P315 não o catalogam. O preparo offline deve trazer previamente uma release exata do binário, registrar SHA-256 do arquivo e versão reportada, e manter os parâmetros do comando P292. Registrar também a revisão da action lida no upstream, SHA do `.config/nextest.toml`, profile, filtros, formato/paths do relatório e, para FIPS, a regra que confere testes flaky. Não inferir a versão que a action instalou só pela tag/SHA da action.

O recibo deve separar: (a) Cargo/rustc do candidato, (b) Nextest e checksum do executável, e (c) commit/hash do workflow/configuração usado como referência. O binário e a configuração precisam estar no cache/área isolada antes da execução; nenhuma instalação online pode ocorrer durante a rodada P35. Se não for possível fixar a versão que o CI usou, registrar a execução P35 como reprodução controlada local da seleção/configuração, sem alegar equivalência de runner CI.

## Limites

P316 não consultou os logs históricos. O follow-up [P317](A00-P317-NEXTEST-HISTORICAL-CI-VERSIONS-2026-12-14.md) encontrou Nextest 0.9.143 no job FIPS consultado e 0.9.152 no Freenet; isso descreve somente aqueles runs, pois os workflows continuam instalando `latest`. Nenhum binário foi baixado/instalado nesta análise e nenhum teste, build, script ou candidato foi executado. Sem alteração de código, dependência, snapshot, ADR, seleção ou arquitetura; cache P35, host aceito e Gate A00 seguem pendentes. [P313 — toolchains/recibos](A00-P313-SBOM-TEST-PROFILE-COVERAGE-2026-12-14.md) · [P35 — matriz](A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md).
