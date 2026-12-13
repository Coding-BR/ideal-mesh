# Registro P229 — visualização SVG dos grafos Cargo

- **Objetivo:** fechar a pendência visual explícita no atlas P225 usando os SBOMs CycloneDX nativos já fixados.
- **Implementação:** comando `atlas cargo-svg` no gerador Rust; posicionamento por menor distância da raiz, arestas diretas/transitivas distinguíveis, tooltip com purl e URL VCS declarada, metadados de commit e hash de entrada.
- **Arquivos:** três SVGs em `docs/analysis/sbom/`, relatório P229, atualização dos índices de análise/auditoria e da continuidade P225/P228.
- **Verificações:** format check passou; compilação e geração executadas em `rust:1.100.1-slim`; XML bem formado; contagens por perfil conferidas e abertura visual no Chrome; `git diff --check` executado antes do commit. `cargo test` não executado.
- **Limites:** projeção estática dos SBOMs `normal,build`; não demonstra feature ativa, conteúdo de binário ou uso runtime e não recompõe pins/licenças enriquecidos P219/P220. Sem alteração de arquitetura, snapshot, dependência de produção, nota ou seleção. Gate A00 pendente.
