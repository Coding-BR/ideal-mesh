# Registro de mudança — cobertura de testes do relógio civil no purge idle FIPS (P366)

- **Data:** 14/12/2026.
- **Objetivo:** comparar cobertura-fonte de saltos do relógio civil no timeout idle nos pins release v0.5.3 e master `b3f8910`.
- **Escopo:** leitura dos testes de sessão e da seam de tempo do master; nenhum candidato, teste ou relógio do host foi executado/alterado.
- **Resultado:** o master contém casos-fonte para passo civil à frente e para trás, verificando diretamente retenção/remoção no purge por relógio monotônico. No arquivo dirigido `src/node/tests/session.rs` do release, os testes idle usam timestamps numéricos explícitos; não há `step_wall` nessa fonte. O helper de hora civil aparece em outras verificações, inclusive rekey, não como teste de salto no purge. Conclusão limitada às fontes revisadas; não demonstra falha operacional nem ausência em todo o repositório release.
- **Arquivos afetados:** relatório P366, este registro, README, CHANGELOG, ETAPA-00, CANDIDATOS, MATRIZ e ficha FIPS.
- **Verificação:** revisão estática de fontes upstream com SHAs fixos; `git diff --check`. Nenhum teste, build ou candidato executado; a CI automática do Ideal Mesh é governança documental e não valida o FIPS.
- **Arquitetura:** sem mudança; snapshots, ADRs, requisitos, notas, seleção, interfaces e pins inalterados.
- **Limites:** existência de teste-fonte não equivale a execução/passagem; a varredura de ausência é limitada ao arquivo de sessão de cada pin. P35 e Gate A00 continuam pendentes.
