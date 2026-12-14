# Registro de mudança — grafo Freenet em container Linux host=alvo (P321)

- **Data:** 14/12/2026.
- **Escopo:** Freenet `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`; Docker image `rust:1.95.0-bookworm@sha256:6258907abe69656e41cd992e0b705cdcfabcbbe3db374f92ed2d47121282d4a1`; kernel WSL2; tree e metadata offline/locked.
- **Resultado:** host-tuple e alvo Linux produzem metadata byte-identical (571 nós). Tree: 18 roots, 534 nós, 1.671 pares e 1.686 pares+kind; todos conciliados. Contra Windows→Linux, 6 arestas/3 nós são exclusivos do Windows e 2 arestas de build são exclusivas do host Linux; nos 534 nós compartilhados, features não diferem.
- **Limite:** container Linux sob WSL2 não é host físico Linux aceito para P35. 16 grupos selecionados ainda têm vários predicates `target`; Nextest não foi executado.
- **Arquitetura e snapshots:** sem alteração de candidato, dependência, ADR, seleção ou snapshot.
- **Verificações:** clone montado somente para leitura; rede do container desativada; Cargo metadata/tree sem build/teste; `git diff --check` passou; nenhum build/teste foi executado.