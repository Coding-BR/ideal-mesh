# Registro P225 — atlas de dependências upstream

- **Objetivo:** consolidar num atlas as dependências dos três SBOMs nativos Linux P217/P218, seguindo a pendência registrada em P212.
- **Escopo:** 909 associações componente/perfil em três perfis; 660 purls únicos de componentes, três raízes, 2.365 arestas dirigidas e 335 repositórios agrupados. Cruzamento com os CSVs P219/P220.
- **Pins:** 643 commits VCS dos archives permanecem como metadata não verificada independentemente. Os sete casos sem `.cargo_vcs_info.json` foram reconciliados a tags/histórico e conteúdo em P223/P225; um commit de symlink continua ambíguo. Três URLs Wasmtime foram inferidas por commit VCS compartilhado.
- **Arquivos:** quatro artefatos de atlas/summary, relatório P225 e atualizações dos índices A00/SBOM.
- **Checagens:** contagens cruzadas com P219/P220; nenhuma associação sem pin ou repositório; nenhum conflito de metadados; `git diff --check` conferido antes do commit. Nenhum build/teste executado.
- **Limites:** fotografias CSV/JSON estáticas; agregador Rust e visualização SVG permanecem pendentes. Sem conclusão jurídica, seleção, nota ou mudança arquitetural. Gate A00 pendente.
