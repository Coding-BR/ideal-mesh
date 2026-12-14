# A00 P258 — comparação dos packages redb, gimli e object

- **Data:** 13/12/2026
- **Objetivo:** comparar os três alvos P244 com seleção explícita de package, preservando o diagnóstico histórico do workspace.
- **Resultado:** as listas Cargo coincidem com os archives (88/88, 56/56, 110/110 paths). Os 245 source blobs comparados coincidem byte a byte com os commits. Cargo.lock não existe nos pins redb/gimli; o do archive object difere do lockfile pinado.
- **Verificação:** cargo package --list --no-verify --offline --package para os três crates; comparação estática de OIDs. A primeira tentativa offline de object falhou por índice local incompleto; após atualizar o índice, a listagem offline repetida passou. git diff --check. Nenhum teste, build ou código de candidato executado.
- **Limite:** listagem e comparação estática não recriam os archives; mensagens P233 e registros P244 permanecem preservados.
- **Arquitetura e snapshots:** sem mudança de arquitetura; ADRs, requisitos, dependências, notas e snapshots permanecem inalterados.
