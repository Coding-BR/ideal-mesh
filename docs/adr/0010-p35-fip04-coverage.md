# ADR-0010 — cobertura FIP-04 nos recibos P35

Estado — implementado na ferramenta local, aguardando revisão independente. Data 15/12/2026.

## Contexto

O adendo P379 acrescenta FIP-04 ao plano P292. O schema 2 definido no ADR-0008 lista FIP-01 a FIP-03 para FIPS e pode apresentar todas as associações como passadas sem FIP-04.

## Decisão

O schema 3 exige também FIP-04 no perfil FIPS. Planos e recibos schema 2 continuam legíveis com suas associações originais. A revisão indica FIP-04 como `not_assessed` e a cobertura agregada como incompleta quando os demais casos passam. Falhas e inconsistências mantêm sua prioridade. O schema 1 continua com cobertura `not_assessed`.

## Consequências

O operador precisa mapear FIP-04 às etapas no schema 3. Os códigos de saída e associações seguem sendo declarações sujeitas à revisão independente. Nenhum recibo aprova P35 ou A00.

## Reversão

Restaurar o revisor anterior preservando os recibos schema 3 para análise com ferramenta compatível.
