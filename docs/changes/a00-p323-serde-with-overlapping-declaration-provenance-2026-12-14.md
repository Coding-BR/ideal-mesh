# Registro de mudança — proveniência `serde_with` (P323)

- **Data:** 14/12/2026.
- **Escopo:** manifests em cache e metadata Linux dos pacotes `freenet-stdlib@0.1.40` e `@0.12.2`, selecionados em P292.
- **Resultado:** cada pacote declara `serde_with` globalmente (sem default features, com `macros`/`alloc`) e sob `cfg(any(unix, windows))` (com default features). Ambas as declarações são ativas em Linux; não são equivalentes e devem continuar separadas na proveniência.
- **Recomendação:** preservar cada declaração e seus campos; derivar a aresta par+kind se pelo menos uma declaração estiver ativa. P322 conta 1.686 arestas e 1.688 declarações ativas.
- **Limites:** inspeção estática local; o archive `.crate` e o checksum do registry não estavam no conjunto de evidências. P35/Gate A00 permanecem pendentes.
- **Arquitetura e snapshots:** nenhum código, dependência, ADR, seleção ou snapshot alterado.
- **Verificações:** manifests, metadata e `.cargo_vcs_info.json` inspecionados; `git diff --check` passou; sem build/teste.
