# Registro de mudança — recomendação de correção da replay window (P373)

- **Data:** 14/12/2026.
- **Objetivo:** especificar a menor ordem de comparação/conversão que elimina narrowing-before-check nos três caminhos de `ReplayWindow` do FIPS `maint`.
- **Escopo:** relatório P373, ampliação dos critérios P292 e índices/resumos A00.
- **Resultado:** comparar `diff`/`shift` como `u64` com a janela 2048 antes de qualquer cast; cobrir replay antigo, salto futuro e guarda direta de `accept`, além dos controles Noise/FMP já planejados.
- **Arquivos afetados:** relatório P373, este registro, plano P292, README, CHANGELOG, ETAPA-00, CANDIDATOS, MATRIZ e FICHA-FIPS.
- **Verificação:** leitura estática de `src/noise/replay.rs` no SHA `968dc97b8db3041aaba8d63eb764fe5c4941882a`, refs públicas e cálculos da sequência; `git diff --check`. Nenhum teste, build, emulação, script ou código candidato foi executado/alterado.
- **Arquitetura:** sem mudança; ADRs, snapshots, requisitos, dependências, interfaces, pins, notas e seleção inalterados.
- **Limites:** recomendação ainda não implementada nem validada pelo upstream; execução `usize::BITS == 32`, controle 64-bit e fixtures Noise/FMP seguem pendentes. P35 e Gate A00 continuam pendentes.
