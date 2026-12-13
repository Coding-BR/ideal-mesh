# A00 P236 — origem provável dos arquivos extras de ring e tracing

Data: 13/12/2026. Tipo: análise estática e documentação; sem release.

## Objetivo e escopo

Investigar os 155 arquivos presentes nos archives registry de `ring@0.17.14` e `tracing@0.1.44`, mas ausentes do repacotamento dos commits P235.

## Resultado

- Para `ring`, o commit pinado documenta a geração de `pregenerated/` via `RING_PREGENERATE_ASM=1`, e o manifest inclui essa pasta. Os 106 arquivos e o campo `dirty=true` são compatíveis com árvore preparada antes do upload; a ação efetiva de publicação não foi comprovada.
- Para `tracing`, o issue upstream #3455 relata a inclusão acidental de `test-macros` temporário em 0.1.44. O relato combina com 49 arquivos/9.315.879 bytes de P235, mas o issue seguia aberto e sem responsável; não há confirmação de mantenedor.
- Ambos mantêm diferenças de membros; nenhum foi declarado equivalente ao source pinado.

## Verificações e limites

Somente leitura de CSVs P235, arquivos oficiais do commit ring e metadata Cargo/issues públicos. Nenhum build script, código ou teste de candidato foi executado. A alteração é documental: **sem mudança de arquitetura**, sem snapshot, seleção ou dependência alterados; Gate A00 permanece PENDENTE.

Relatório: [P236](../analysis/A00-P236-RING-TRACING-ARCHIVE-EXTRA-FILES-2026-12-13.md).
