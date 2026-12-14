# A00 P365 — domínio do relógio no timeout idle do FIPS

Data: 14/12/2026. Análise estática dos pins do P364; nenhum candidato, build ou teste foi executado.

## Objetivo e critérios de aceite

Qualificar a comparação P364 rastreando a fonte temporal efetivamente usada pelo timeout de sessão no release FIPS v0.5.3 e no master b3f8910.

Aceite:

1. Identificar o relógio fornecido pelo caminho de produção para last_activity e purge_idle_sessions em cada SHA.
2. Determinar se uma alteração do relógio civil pode modificar o prazo de expiração.
3. Distinguir igualdade do predicado de atividade de equivalência temporal integral.
4. Atualizar a síntese A00 sem alterar arquitetura, nota, seleção ou pin.

## Escopo, riscos e interfaces

- **Escopo:** fonte de now, last_activity e purge idle; relógios usados pelos dois SHAs.
- **Fora do escopo:** mudança de upstream, execução em runtime, simulação de ajuste de relógio e análise de todos os usos de tempo do FIPS.
- **Interface observada:** função interna Node::now_ms no release, SessionClock/SessionInstant e purge_idle_sessions nos pins comparados.
- **Risco:** se os domínios de relógio forem tratados como intercambiáveis, uma conclusão sobre predicado pode esconder diferenças após ajuste de hora do sistema.
- **Aceite da conclusão:** relatar efeitos apenas como consequência estática do código e não como falha operacional reproduzida.

## Evidência por SHA

| Pin | Fonte do instante usado no timeout | Regra do sweep |
|---|---|---|
| FIPS v0.5.3 — f4a5b4a8e61e340e6be7551608109a5c399f8353 | Node::now_ms retorna milissegundos desde UNIX_EPOCH via SystemTime; handlers de sessão passam esse valor para criação, touch e estabelecimento. [Relógio e atualização](https://raw.githubusercontent.com/jmcorgan/fips/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/session.rs#L3480-L3486) · [touch só para dados/estabelecimento](https://raw.githubusercontent.com/jmcorgan/fips/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/session/mod.rs#L431-L437) | now_ms menos last_activity > timeout para entradas Established. [Sweep release](https://raw.githubusercontent.com/jmcorgan/fips/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/timeout.rs#L664-L700) |
| FIPS master — b3f89101f18eb8beeb3b25706df83231d5b9df72 | SessionInstant é o instante de SessionClock = HostClock. A documentação da clock declara que ela é monotônica e não se move quando há step do relógio do sistema. [Clock da sessão](https://raw.githubusercontent.com/jmcorgan/fips/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips/src/node/session/mod.rs#L32-L40) · [HostClock monotônico](https://raw.githubusercontent.com/jmcorgan/fips/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips/src/time/mod.rs#L90-L107) | Duração monotônica desde last_activity > timeout para entradas estabelecidas. [Sweep master](https://raw.githubusercontent.com/jmcorgan/fips/b3f89101f18eb8beeb3b25706df83231d5b9df72/crates/fips/src/node/handlers/timeout.rs#L591-L629) |

## Implicações estáticas

No release, now_ms usa SystemTime e, se a leitura vier antes de UNIX_EPOCH, retorna zero. O purge aplica saturating_sub entre esse valor e last_activity. Portanto:

- Um salto para frente do relógio pode fazer muitas sessões parecerem vencidas na próxima varredura e antecipar sua remoção.
- Um salto para trás pode deixar now_ms abaixo de last_activity; saturating_sub então produz idade zero até o relógio alcançar novamente o valor anterior, adiando a remoção.
- O atraso ou a antecipação efetivos dependem da magnitude/duração do salto, do timeout e do momento do próximo tick; nenhum deles foi medido nesta análise.

No master fixado, SessionInstant usa HostClock baseado em instante monotônico. Um ajuste do relógio civil não altera a duração que o purge mede. Essa propriedade é explicitada na implementação da clock; não depende de converter os instantes para Unix ms usados em logs ou na API de controle.

## Relação com P364

P364 continua correto quanto à regra de atividade examinada: nos dois SHAs, last_activity de dados de aplicação governa o purge, e concluir um rekey não reinicia esse campo. O timestamp de rekey pendente encontrado no release também continua distinto do purge.

A síntese de “mesma semântica” precisa, porém, ser lida com escopo: há igualdade do evento de atividade que o predicado observa, mas não equivalência do domínio de tempo. Somente no release o cálculo depende do relógio civil; o master usa tempo monotônico. Esta diferença não demonstra que o release tenha falhado em runtime, nem altera a conclusão restrita de P364 sobre atividade/rekey.

## Cobertura e limites

O código permite inferir o comportamento do predicado sob um salto de relógio, mas a análise não executou nenhum processo nem alterou a hora do sistema. O P364 leu testes de purge e rekey; esse inventário de testes não demonstra a reação do caminho de produção do release a uma mudança de SystemTime. Não atribuo presença ou ausência de um teste específico além das fontes dirigidas.

Sem alteração de nota, seleção, requisito, snapshot, arquitetura ou interface pública. P35 e Gate A00 continuam pendentes.

## Referências locais

- [P364 — comparação do predicado idle/rekey](A00-P364-FIPS-V053-VS-MASTER-IDLE-REKEY-SEMANTICS-2026-12-14.md).
- [P363 — cobertura idle/rekey no master](A00-P363-FIPS-IDLE-REKEY-TEST-COVERAGE-RECHECK-2026-12-14.md).
- [P292 — plano de validação comparativa](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md).
