# Registro de mudança — avaliação target cfg Freenet Linux (P322)

- **Data:** 14/12/2026.
- **Escopo:** pin Freenet `.177`, Cargo/rustc 1.95.0, alvo x86_64 Linux GNU, metadata P321 e árvore combinada P292.
- **Resultado:** os 1.686 pares+kind têm declaração ativa; zero sem correspondência/ativa. Dos 16 grupos com predicates múltiplos, 14 têm exatamente um ativo; dois pares `freenet-stdlib → serde_with` têm `*` e `cfg(any(unix, windows))` ativos, totalizando 1.688 declarações ativas distintas.
- **Limites:** avaliador descartável; chaves cfg ausentes tratadas como falsas; resultado só vale para o alvo/perfil consultados. Os dois pares sobrepostos exigem política de proveniência no sidecar; P35 segue pendente.
- **Arquitetura e snapshots:** nenhum código, dependência, ADR, seleção ou snapshot alterado.
- **Verificações:** Cargo metadata/tree e `rustc --print cfg` somente leitura; sem build/teste; `git diff --check` passou.