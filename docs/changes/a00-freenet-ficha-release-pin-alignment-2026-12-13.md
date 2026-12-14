# A00 P253 — alinhamento do pin Freenet na ficha

- **Data:** 13/12/2026
- **Objetivo e escopo:** corrigir o release-base desatualizado no cabeçalho da ficha Freenet e manter separados release e branch móvel.
- **Mudanças:** `v0.2.177` (`725d894a545d5c80abed12f53253413d800f336f`) passa a constar como release-base da ficha; `v0.2.176` permanece como baseline das revisões iniciais; `main` (`50ebd687ca3ef9cf9075032af3328b58d05c49bf`) permanece ponteiro móvel observado em P252.
- **Verificação:** confronto documental com P210/P215/P216/P217/P252; `git diff --check`. Nenhum código de candidato executado.
- **Limites:** corrigir a identificação do pin não demonstra equivalência entre branch e release, nem completa auditoria ou revisão legal.
- **Arquitetura e snapshots:** sem mudança de arquitetura; ADRs, requisitos e snapshots permanecem inalterados.
