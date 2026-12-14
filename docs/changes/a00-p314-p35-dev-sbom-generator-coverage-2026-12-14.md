# Registro de mudança — perfis dev e cobertura do gerador SBOM (P314)

- **Data:** 14/12/2026.
- **Objetivo:** especificar os grafos de teste que faltam em P35 e conferir o suporte do gerador atual.
- **Escopo:** manifests/workflows nos commits fixados P292; leitura estática de `tools/mesh-architecture/src/sbom.rs`; documentação P292/P35/Etapa-00/README/CHANGELOG.
- **Resultado:** FIPS separa Nextest, profiling, exemplos e 32-bit; Freenet usa seleção workspace/features própria; libp2p separa perfil produto, Relay e CI all-features. O gerador limita-se a um pacote/raiz e arestas normal/build, por isso nenhum SBOM dev/workspace foi emitido.
- **Arquitetura e snapshots:** sem mudança de arquitetura, requisito, ADR, dependência, seleção ou snapshot.
- **Verificações:** leitura estática e `git diff --check`; nenhum teste, build, comando Cargo contra candidato, script, benchmark ou runtime foi executado.
- **Limites:** dependências diretas de manifest não são o grafo transitivo; feature unification do workspace Freenet ainda precisa ser representada corretamente. P35 e Gate A00 permanecem pendentes.
