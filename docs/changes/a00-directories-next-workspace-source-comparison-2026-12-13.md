# A00 P256 — comparação de directories-next no workspace

- **Data:** 13/12/2026
- **Objetivo:** concluir a comparação estática de directories-next@2.0.0, cujo membro directories/ não foi selecionado quando P233 apontou Cargo à raiz do workspace.
- **Resultado:** SHA-256 e commit VCS do archive conferem com P219/P231. O manifest original e os 11 membros de source coincidem por OID com os blobs fixados em directories/. A listagem Cargo tem 14 itens; o archive contém 13, com Cargo.lock da workspace como único item extra na lista.
- **Verificação:** cargo package --list --no-verify --offline apenas no manifest do membro; comparação estática de OIDs e membros tar; git diff --check. Nenhum teste, build ou código do candidato executado.
- **Efeito:** com P255, três das cinco linhas P243 estão comparadas pelo caminho correto; http e reqwest continuam abertos. Registros históricos P233/P243 preservados.
- **Arquitetura e snapshots:** sem mudança de arquitetura; ADRs, requisitos, dependências, notas e snapshots permanecem inalterados.
