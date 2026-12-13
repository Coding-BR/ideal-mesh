# Registro P217 — SBOM Freenet nativo Linux

- **Mudança:** adicionado o comando nativo `mesh-architecture sbom cargo`, com resolução Cargo offline/locked, arestas de dependências `normal,build`, referências purl estáveis, hash de `Cargo.lock` normalizado para LF, verificação do checkout e host de build no CycloneDX.
- **Artefato:** SBOM CycloneDX 1.6 para Freenet `v0.2.177`, host/alvo `x86_64-unknown-linux-gnu`; 403 nós incluindo raiz e 1.169 arestas.
- **Correção de escopo:** P25/P216 coletaram em host Windows com alvo Linux; os números descrevem build cruzado com dependências de build Windows. P217 registra o grafo Linux nativo e documenta as três identidades condicionadas ao host.
- **Verificações:** formatação e `cargo check --locked --workspace` passaram no contêiner oficial Rust 1.100.1; CycloneDX CLI 0.33.1 validou schema 1.6; segunda emissão reproduziu o SHA-256 `36a11871226a8a1b446ddf0006036e7410bce81569c670726a23ffc04ce3ff5e`.
- **Arquivos/índices:** `tools/mesh-architecture/src/main.rs`, `tools/mesh-architecture/src/sbom.rs`, SBOM e relatórios P217/P216/P215/P25, `README.md`, `CHANGELOG.md`, `docs/audit/ETAPA-00.md`, `CANDIDATOS.md`, `MATRIZ.md` e `FICHA-FREENET.md`.
- **Limites:** sem testes de suíte, build ou execução de candidato, benchmarks, validação dos archives `.crate` ou revisão legal; Gate A00 continua pendente.
