# Registro de mudança — reconciliação Cargo tree/metadata (P320)

- **Data:** 14/12/2026.
- **Objetivo:** cruzar as arestas `normal,build,dev` do perfil Freenet P292 com `dep_kinds` do Cargo metadata em host Windows e alvo Linux.
- **Escopo:** clone limpo de Freenet `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`; Cargo 1.95.0; tree e metadata offline/locked; somente documentação do repositório Ideal Mesh foi alterada.
- **Resultado:** a árvore selecionada tem 18 roots, 537 nós `name@version`, 1.675 pares source→dependency e 1.690 pares tipados. Todos os pares e kinds correspondem à união de metadata host+Linux: zero ausentes ou não correspondentes. Entre as arestas tipadas, 6 são só do host, 70 só do alvo e 1.614 comuns. Entre os pares+kind selecionados, 16 têm múltiplos `target` (23 grupos no metadata host+Linux inteiro); a resolução da condição para sidecar segue pendente.
- **Limites:** tree aproxima a seleção Cargo e não demonstra as unidades efetivas do Nextest; metadata não respeita `--exclude`; host Windows→Linux não substitui coleta nativa Linux; os predicates `target` não foram avaliados para emissão de sidecar.
- **Arquitetura e snapshots:** nenhuma mudança de arquitetura, dependência, ADR, seleção ou snapshot.
- **Verificações:** Cargo metadata/tree somente leitura; nenhum build, script, teste, benchmark ou runtime. `git diff --check` passou; nenhum build ou teste foi executado.