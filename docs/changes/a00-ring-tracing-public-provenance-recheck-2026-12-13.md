# Registro de mudança — recheck público de proveniência de `ring` e `tracing`

- **Data:** 13/12/2026
- **Etapa:** A00, análise estática de proveniência de archives Cargo.
- **Objetivo e escopo:** registrar o recheck da Discussion #2460 do `ring` e do issue #3455 do `tracing`, e relacionar o estado público às diferenças de membership já medidas em P235.
- **Resultado:** `ring` recebeu pedido público de logs, identificação da toolchain e mapeamento de objetos, ainda sem resposta. O issue `tracing` continua sem resposta humana. A consulta não confirma a causa das diferenças dos archives; os 106 membros extras de `ring`, os 49 de `tracing` e seus hashes permanecem inalterados. Nenhum crate é promovido a equivalente.
- **Arquivos atualizados:** relatório P260, `CHANGELOG.md`, `README.md`, `docs/audit/ETAPA-00.md`, `docs/audit/MATRIZ.md`, `docs/audit/CANDIDATOS.md` e este registro.
- **Verificação:** `git diff --check`; leitura das páginas upstream e comparação documental com P235/P241/P242. Nenhum build, teste, Cargo, script ou código de candidato foi executado.
- **Arquitetura e snapshots:** sem mudança de arquitetura; ADRs, requisitos, dependências, notas e snapshots permanecem inalterados.
- **Limite:** não foram obtidos logs do publicador nem confirmação de mantenedor; Gate A00 continua PENDENTE.
