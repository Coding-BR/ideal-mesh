# A00 P368 — qualificação da seam de relógio nos testes idle do FIPS master

Data: 14/12/2026. Leitura estática do FIPS master `b3f89101f18eb8beeb3b25706df83231d5b9df72`; nenhum teste, build ou candidato foi executado.

## Objetivo e aceite

Qualificar P366 distinguindo a mudança real do relógio civil do host dos offsets de relógio injetados pelo harness do master.

Aceite:

1. Rastrear exatamente o que `step_wall` e `advance` alteram sob `cfg(test)`.
2. Confirmar se os casos de purge idle modificam `SystemTime` ou usam um relógio virtual por thread.
3. Delimitar a propriedade testada em relação ao caminho de produção e a workers de runtime.
4. Corrigir a síntese P366 sem alterar arquitetura, pin, notas ou seleção.

## Escopo, risco e interfaces

- **Escopo:** seam em `crates/fips/src/time/mod.rs`, `HostClock` e os dois testes de purge por passo civil em `crates/fips/src/node/tests/session.rs`.
- **Fora do escopo:** execução dos testes, ajuste do relógio do host, confirmação dinâmica de comportamento do SO ou teste do tick loop/worker multi-thread.
- **Interfaces:** `wall_ms()` soma `WALL_STEP` à leitura de `system_ms()` apenas em builds de teste; `HostClock::now()` usa `Instant::now()` com eventual `MONO_ADVANCE`/`FROZEN` em `cfg(test)`. `step_wall` e `advance` são hooks separados.
- **Risco:** o nome dos testes fala em “system clock step”; sem a leitura da seam, isso pode ser confundido com uma alteração real de `SystemTime`.

## Evidência por SHA

| Fonte | Evidência e alcance |
|---|---|
| `time/mod.rs` | `wall_ms()` obtém `system_ms()` e, apenas com `cfg(test)`, soma o offset local `WALL_STEP`. `system_ms()` lê `SystemTime::now()` sem modificá-lo. [wall_ms/system_ms](https://raw.githubusercontent.com/jmcorgan/fips/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips/src/time/mod.rs#L53-L68) |
| Hooks de teste | `WALL_STEP`, `MONO_ADVANCE` e `FROZEN` são `thread_local!`. A documentação declara que cada teste tem sua thread e que o offset não alcança workers de um runtime multi-thread. `step_wall` afeta `wall_ms`, sem afetar `HostClock`/`mono_ms`; `advance` afeta `HostClock`/`mono_ms`, sem afetar `wall_ms`. [hooks por thread](https://raw.githubusercontent.com/jmcorgan/fips/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips/src/time/mod.rs#L156-L186) |
| `HostClock` | Em builds de produção, a implementação usa `std::time::Instant::now()`. Em testes, usa o instante monotônico com eventual freeze/avanço injetado; a implementação declara que o salto civil do SO não move esse relógio. [HostClock](https://raw.githubusercontent.com/jmcorgan/fips/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips/src/time/mod.rs#L90-L107) |
| Testes idle | Os dois testes usam `step_wall`, chamam `node.purge_idle_sessions(Node::session_now())` diretamente e verificam retenção após offset positivo e purge após offset negativo mais avanço monotônico. São regressões unitárias da independência entre os relógios injetados; não mudam o relógio do host nem exercitam o worker/tick loop de produção. [testes no master](https://raw.githubusercontent.com/jmcorgan/fips/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips/src/node/tests/session.rs#L10414-L10448) |

## Conclusão estática

Os testes do master exercitam a separação entre o relógio civil simulado e o tempo monotônico no caminho unitário direto do purge. Eles não alteram `SystemTime` do sistema, não demonstram um ajuste real do host e, pela documentação da seam, o offset não alcança workers de um runtime multi-thread. A implementação de produção usa `Instant` em `HostClock`, mas esse efeito não foi medido ou reproduzido nesta análise.

Assim, P366 continua correto quanto à existência de dois casos-fonte no master, mas sua frase “passo do relógio do sistema” precisava de qualificação: o mecanismo é um offset de teste por thread. O contraste com o release permanece estático: release v0.5.3 usa `SystemTime` no purge e suas fontes de teste não oferecem o hook correspondente que P367 procurou.

Sem mudança de arquitetura, requisito, nota, seleção, snapshot, ADR, interface pública ou pin. P35 e Gate A00 continuam pendentes.

## Referências locais

- [P367 — busca ampliada no release v0.5.3](A00-P367-FIPS-V053-WHOLE-TREE-IDLE-CLOCK-TEST-SEARCH-2026-12-14.md).
- [P366 — comparação inicial da cobertura-fonte](A00-P366-FIPS-IDLE-WALL-CLOCK-TEST-COVERAGE-2026-12-14.md).
- [P365 — domínio do relógio no purge idle](A00-P365-FIPS-SESSION-IDLE-CLOCK-DOMAIN-RECHECK-2026-12-14.md).
