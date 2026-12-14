# A00 P255 — comparação de crates membros de workspaces

- **Data:** 13/12/2026
- **Objetivo:** fechar duas linhas P243 sem artifact esperado no P233 por seleção da raiz em vez do manifest membro.
- **Escopo:** `rand_chacha@0.3.1` em `rand_chacha/` e `dirs-sys-next@0.1.2` em `dirs-sys/`; relatório, CSV e atualização de fichas/índices.
- **Resultado:** checksums de archive conferidos com P219/P231; a listagem Cargo no manifest membro bate com os arquivos dos `.crate`, exceto `Cargo.lock` de workspace. 9/9 e 7/7 OIDs de membros source coincidem com os commits pinados.
- **Verificação:** `cargo package --list --no-verify --offline` apenas para listar arquivos; comparação estática de OIDs Git. `git diff --check`. Nenhum teste, build ou código do candidato executado.
- **Limites:** não recria o processo/publicação do crate nem altera CSV P233; três outros artifacts P243 e os três erros P244 permanecem sem comparação corrigida.
- **Arquitetura e snapshots:** sem mudança de arquitetura; ADRs, requisitos, dependências, notas e snapshots permanecem inalterados.
