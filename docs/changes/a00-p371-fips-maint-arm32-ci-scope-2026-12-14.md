# Registro de mudança — alcance da CI ARM32 FIPS `maint` (P371)

- **Data:** 14/12/2026.
- **Objetivo:** qualificar o que a CI pública do branch FIPS `maint` demonstra para replay ARM32.
- **Escopo:** `.github/workflows/ci.yml` em `968dc97b8db3041aaba8d63eb764fe5c4941882a` e run Actions `49278500386`.
- **Resultado:** CI `maint` terminou verde; o job Android armv7 executou somente `cargo ndk ... clippy --lib`, enquanto os unit tests passaram no runner Linux padrão. Não há runtime replay ARM32 no run.
- **Arquivos afetados:** relatório P371, este registro e resumos README/CHANGELOG/ETAPA-00/CANDIDATOS/MATRIZ/FICHA-FIPS.
- **Verificação:** inspeção do workflow e consulta de jobs/conclusões no run público. Nenhum teste/build foi iniciado nesta máquina.
- **Arquitetura:** sem mudança; snapshots, ADRs, requisitos, dependências, interfaces, pins, notas e seleção inalterados.
- **Limites:** Actions verde e cross-check não substituem a execução da fixture em processo ARM32 nem a validação pós-correção.
