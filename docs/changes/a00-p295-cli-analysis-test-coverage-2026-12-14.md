# Registro de mudança — cobertura da CLI de análise (P295)

- **Data:** 14/12/2026.
- **Objetivo:** confrontar a suíte do crate e a CI G0 com os novos subcomandos que processam dependências e archives.
- **Escopo/interfaces:** inventário estático de `#[test]`, `.github/workflows/architecture.yml`, P233/P234 e P294. Nenhum código/workflow modificado.
- **Resultado:** seis testes existentes cobrem snapshots/diff; nenhum módulo de teste foi encontrado para SBOM, source pins ou source compare; workflow não chama esses subcomandos. P233/P234 são execuções históricas do corpus, sem equivalência com regressão de falhas/archives hostis/limpeza.
- **Verificação:** `rg` sobre o crate e leitura do workflow/relatórios; nenhum teste/build/script executado.
- **Limites:** ausência de teste encontrado não prova comportamento incorreto; análise de source não demonstra estado atual de CI. Mudanças futuras na CLI precisam de testes determinísticos e compatíveis com P35. Gate A00 permanece PENDENTE.
