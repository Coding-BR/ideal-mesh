# A00 P366 — cobertura de testes do relógio civil no purge idle FIPS

Data: 14/12/2026. Comparação estática das fontes de teste nos pins avaliados em P365; nenhum teste ou candidato foi executado.

## Objetivo e critérios de aceite

Comparar se os testes-fonte dirigidos de sessão cobrem o efeito de um salto do relógio civil sobre `purge_idle_sessions` no release FIPS v0.5.3 e no master `b3f8910`.

Aceite:

1. Identificar os casos-fonte que avançam ou recuam o relógio e verificam diretamente o purge idle.
2. Distinguir cobertura escrita no branch de execução observada nesta análise.
3. Delimitar qualquer ausência à fonte de teste examinada, sem transformar ausência em falha de runtime.
4. Atualizar a síntese A00 sem alterar arquitetura, notas, seleção ou pins.

## Escopo, riscos e interfaces

- **Escopo:** testes em `session.rs` nos dois SHAs, teste hook temporal do master e ligação entre relógio de produção e purge.
- **Fora do escopo:** execução de testes, alteração do relógio do host, reprodução de defeito, varredura integral de todos os módulos upstream ou alteração do FIPS.
- **Interfaces observadas:** no release, purge recebe `u64` em Unix ms; no master, recebe `SessionInstant`. O teste do master usa `step_wall`, `advance` e `Node::session_now()`.
- **Risco:** não encontrar um caso em `session.rs` não prova sozinho que inexiste cobertura em todos os módulos/workflows do release. A conclusão fica limitada às fontes dirigidas abaixo.
- **Critério de interpretação:** existência de teste no source não significa que ele foi executado nesta tarefa nem que passou.

## Evidência por SHA

| Pin | Casos-fonte dirigidos | Resultado observado no código de teste |
|---|---|---|
| FIPS v0.5.3 — `f4a5b4a8e61e340e6be7551608109a5c399f8353` | Os testes `test_purge_idle_sessions_removes_expired` e `test_purge_idle_sessions_keeps_active` chamam o purge com timestamps numéricos fornecidos pela fixture. [Testes idle no release](https://raw.githubusercontent.com/jmcorgan/fips/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/session.rs#L3307-L3359) | A fonte dirigida testa idades e atividade usando `now_ms` explícito, sem avançar/recuar o relógio do sistema. A busca por `step_wall` nessa fonte não encontrou ocorrência. Há um helper `wall_clock_ms()` baseado em `SystemTime`, usado em casos de rekey/estado relacionado, mas isso não testa o purge idle após salto civil. [Helper e caso de rekey](https://raw.githubusercontent.com/jmcorgan/fips/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/session.rs#L7442-L7480) |
| FIPS master — `b3f89101f18eb8beeb3b25706df83231d5b9df72` | `an_established_session_survives_a_forward_wall_clock_step_past_the_idle_timeout` aplica offset civil simulado positivo maior que o timeout e espera que a sessão recém tocada permaneça. `a_backward_wall_clock_step_does_not_hold_the_idle_purge` aplica offset negativo, avança o tempo monotônico injetado além do timeout e espera remoção. [Testes master para offsets de relógio](https://raw.githubusercontent.com/jmcorgan/fips/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips/src/node/tests/session.rs#L10411-L10448) | Os testes verificam diretamente o purge idle sob relógios simulados separados por hook. `step_wall` altera apenas o `wall_ms` desta thread de teste; `advance` move o `HostClock` de teste. Nenhum deles altera o relógio do SO, e o hook não alcança workers multi-thread. [Seam e hooks de teste](https://raw.githubusercontent.com/jmcorgan/fips/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips/src/time/mod.rs#L53-L68) · [Escopo por thread](https://raw.githubusercontent.com/jmcorgan/fips/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips/src/time/mod.rs#L156-L186) · [Qualificação P368](A00-P368-FIPS-MASTER-IDLE-CLOCK-TEST-SEAM-QUALIFICATION-2026-12-14.md) |

## Conclusão estática

No `master` fixado, há casos-fonte explícitos para os dois sentidos do offset virtual e a decisão do purge. Eles demonstram a separação no caminho unitário direto entre a leitura civil simulada e o `HostClock` monotônico; não mudam `SystemTime` do host nem exercitam worker/tick loop multi-thread. Na fonte de sessão do release v0.5.3, os testes dirigidos passam valores de tempo diretamente ao purge e não exercitam um salto de `SystemTime`; os usos localizados de `wall_clock_ms()` pertencem a outras verificações, incluindo rekey. Isso diferencia a cobertura-fonte entre os pins, sem demonstrar que o release falha em runtime ou que todo o repositório release carece de qualquer teste semelhante.

Os testes do master não foram executados nesta análise. O workflow de governança do repositório Ideal Mesh também não valida o FIPS upstream. P365 continua descrevendo a diferença de relógio de produção; P366 compara a cobertura-fonte e P368 qualifica o alcance dos hooks simulados.

Sem alteração de nota, seleção, requisito, snapshot, arquitetura, ADR, interface pública ou pin. P35 e Gate A00 continuam pendentes.

## Referências locais

- [P365 — domínio do relógio no timeout idle](A00-P365-FIPS-SESSION-IDLE-CLOCK-DOMAIN-RECHECK-2026-12-14.md).
- [P364 — semântica idle/rekey](A00-P364-FIPS-V053-VS-MASTER-IDLE-REKEY-SEMANTICS-2026-12-14.md).
- [P368 — qualificação da seam de relógio nos testes master](A00-P368-FIPS-MASTER-IDLE-CLOCK-TEST-SEAM-QUALIFICATION-2026-12-14.md).
