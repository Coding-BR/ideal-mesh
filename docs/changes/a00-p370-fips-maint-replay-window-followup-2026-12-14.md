# Registro de mudança — follow-up FIPS `maint` (P370)

- **Data:** 14/12/2026.
- **Objetivo:** revalidar se a branch pública de manutenção FIPS corrige o narrowing da replay window identificado em P296/P369.
- **Escopo:** refs remotos e leitura estática de `maint` `968dc97b8db3041aaba8d63eb764fe5c4941882a`, incluindo o commit `a3615284` e testes relacionados.
- **Resultado:** `a3615284` evita panic quando `accept` recebe diretamente um counter fora da janela e limita ciphertexts grandes no decrypt explícito. Os casts `diff as usize`/`shift as usize` continuam; não foi localizado teste de alias acima de `2^32`. A sequência P369 ainda é relevante para esse branch.
- **Arquivos afetados:** relatório P370, este registro e resumos README/CHANGELOG/ETAPA-00/CANDIDATOS/MATRIZ/FICHA-FIPS.
- **Verificação:** consulta `git ls-remote`, fetch do branch `maint` no checkout temporário de pesquisa e leitura estática dos objetos fixados. Nenhum teste, build, emulador, script ou candidato foi executado.
- **Arquitetura:** sem mudança; snapshots, ADRs, requisitos, dependências, interfaces, pins de release, notas e seleção inalterados.
- **Limites:** branch móvel pode avançar; resultado de runtime ARM32, fix upstream e alcance operacional continuam sem comprovação.
