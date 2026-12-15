# ADR-0008 — associação de casos P292 aos recibos P35

Estado: implementado na ferramenta local, aguardando revisão independente. Data: 2026-12-15.

## Contexto

O schema 1 do recibo P463 confere a correspondência entre etapas e plano. Um plano consistente pode cobrir apenas uma parte dos casos P292.

## Decisão

Planos e recibos schema 2 incluem a associação de cada caso P292 aplicável ao candidato a uma ou mais etapas do plano. O revisor confere a lista e relata o estado das etapas referidas. O schema 1 continua legível com cobertura de casos `not_assessed`.

## Consequências

A associação e os códigos de saída são declarações do operador. O revisor independente deve verificar o conteúdo dos logs, a correspondência dos comandos com os casos e as decisões aplicáveis. Nenhum schema aprova P35 ou um candidato.

Para reverter, restaurar o revisor anterior e usar o schema 1, mantendo os recibos schema 2 arquivados para revisão apropriada.
