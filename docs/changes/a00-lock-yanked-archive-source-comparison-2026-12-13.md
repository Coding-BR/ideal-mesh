# A00 P259 — comparação dos archives e locks de cinco crates

- **Data:** 13/12/2026
- **Objetivo:** comparar source dos cinco archives cujos processos P233 falharam por lock atualizado ou resolução yanked.
- **Resultado:** 91/91 source blobs coincidem com os commits/subpaths fixados. As listas Cargo coincidem em quatro crates; hex-conservative produz quatro paths adicionais na listagem atual e nenhum archive-only. Locks foram comparados separadamente: base256emoji tem lock desatualizado só no source; base45 tem locks diferentes; os outros três têm Cargo.lock no archive, ausente do pin.
- **Verificação:** cargo package --list --no-verify com package explícito; comparação estática de OIDs e membership; git diff --check. Nenhum teste, build ou código de candidato executado.
- **Limite:** listagem e comparação de arquivos não recriam os .crate nem demonstram a sequência do publicador; CSVs P233/P245 preservados.
- **Arquitetura e snapshots:** sem mudança de arquitetura; ADRs, requisitos, dependências, notas e snapshots permanecem inalterados.
