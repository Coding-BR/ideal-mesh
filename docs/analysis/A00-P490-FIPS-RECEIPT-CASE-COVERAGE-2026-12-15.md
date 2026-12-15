# A00 P490 — cobertura de FIP-04 no revisor P35

O adendo P379 do plano P292 inclui FIP-04, relativo à janela de replay por época. O formato P471 exigia FIP-01 a FIP-03 no mapa de etapas FIPS. Um relatório com todas essas etapas concluídas podia indicar cobertura agregada passada sem FIP-04.

## Formato atual

Planos e recibos schema 3 mantêm os campos do schema 2. Para FIPS, `case_steps` exige `P292-COM-01`, `P292-COM-02` e `P292-FIP-01` a `P292-FIP-04`. Os conjuntos de Freenet e rust-libp2p permanecem iguais aos de P471.

No schema 2, o revisor preserva a leitura dos mapas FIPS originais e registra FIP-04 como `not_assessed`. O agregado fica `incomplete` quando as demais associações passam. Falhas ou inconsistências mantêm sua prioridade. O schema 1 continua com cobertura `not_assessed`.

## Revisão

FIP-04 requer evidência da janela por época, incluindo autenticação inválida sem avanço, frame alto autenticado, cutover, drain e nova sessão. O revisor confere associações e resultados declarados. A revisão independente deve verificar os logs e as condições de cada caso no [plano P292](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md) e no [adendo P379](A00-P379-FIPS-HIGH-COUNTER-EPOCH-SCOPE-RECHECK-2026-12-14.md).

O formato não executa o candidato e não concede aceite P35 ou A00. Consulte a [decisão de formato](../adr/0010-p35-fip04-coverage.md).
