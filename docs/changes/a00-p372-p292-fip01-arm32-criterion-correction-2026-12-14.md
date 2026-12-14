# Registro de mudança — correção do critério P292-FIP-01 (P372)

- **Data:** 14/12/2026.
- **Objetivo:** corrigir a sequência ARM32 no plano comparativo P292 à constante efetiva do FIPS v0.5.3.
- **Escopo:** somente critério P292-FIP-01 e referências nos resumos A00.
- **Resultado:** `REPLAY_WINDOW_SIZE` é 2048; o caso agora aceita `0`, `2048` e `2^32+1`, e verifica rejeição da cópia de `0`. O counter intermediário é necessário porque o `shift` também é convertido para `usize` em `accept`.
- **Arquivos afetados:** relatório P372, este registro, plano P292 e resumos README/CHANGELOG/ETAPA-00/CANDIDATOS/MATRIZ/FICHA-FIPS.
- **Verificação:** leitura estática da constante/sequência no pin e `git diff --check`. Nenhum teste, build, emulação, script ou candidato foi executado.
- **Arquitetura:** sem mudança; snapshots, ADRs, requisitos, dependências, interfaces, pins, notas e seleção inalterados.
- **Limites:** plano corrigido não substitui runtime ARM32 nem valida correção upstream; P35 e Gate A00 permanecem pendentes.
