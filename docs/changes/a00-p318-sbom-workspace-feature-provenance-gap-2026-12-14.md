# Registro de mudança — proveniência de features SBOM workspace (P318)

- **Data:** 14/12/2026.
- **Objetivo:** encontrar requisitos ainda ausentes no desenho P315 antes de alterar o gerador para P35.
- **Escopo:** leitura estática de `sbom.rs`, `dependency_atlas.rs`, testes `main.rs`, seleção P292/P314 e documentação atual Cargo metadata/tree; índices P315/P292/P35/ETAPA-00/README/CHANGELOG.
- **Resultado:** o metadata local não recebe flags de feature/alvo e o grafo não consome `resolve.features/dep_kinds`; cargo tree fixa normal/build e só imprime `{p}`; CycloneDX não registra features resolvidas por dependência. Seis testes existentes são de snapshot/diff/validação e não cobrem o gerador SBOM. P315 precisa acrescentar features resolvidas por Package ID ao sidecar, mantendo-as distintas das flags pedidas e das roots/exclusions do workspace.
- **Limites técnicos:** a documentação do Cargo diz que `cargo tree` aproxima a seleção de `cargo test`, sem garantir equivalência de unidades compiladas; metadata resolve o workspace mas não oferece `--exclude`. A proposta ainda deve ser reconciliada com Cargo 1.94.1/1.95.0 dos pins. Nenhum teste, build, comando Cargo contra candidato ou mudança de código foi feito.
- **Arquitetura e snapshots:** sem mudança de arquitetura, requisitos, dependência, ADR, seleção ou snapshot. P35 e Gate A00 continuam pendentes.
- **Verificações:** leitura estática e `git diff --check`; sem validação em runtime.
