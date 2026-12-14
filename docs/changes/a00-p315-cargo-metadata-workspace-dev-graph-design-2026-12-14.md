# Registro de mudança — desenho do grafo Cargo dev/workspace (P315)

- **Data:** 14/12/2026.
- **Objetivo:** determinar um método fiel de coleta para os perfis de teste ausentes em P35.
- **Escopo:** docs Cargo metadata/tree, `tools/mesh-architecture/src/sbom.rs` e seleção de teste P292.
- **Resultado:** metadata fornece Package IDs, edge kinds e features; cargo tree fornece workspace/exclusions/features. Proposta combina seleção Cargo tree com IDs metadata, falha em colisões `name@version`, emite um BOM por root real e guarda kinds num sidecar porque CycloneDX `dependsOn` não os distingue. O atlas atual aceita somente três perfis, logo o corpus de N raízes exige fluxo próprio; P217/P218 e seus comandos ficam isolados.
- **Arquitetura e snapshots:** sem mudança de arquitetura, requisito, dependência, ADR, seleção ou snapshot.
- **Verificações:** leitura estática do código próprio e documentação oficial Cargo; nenhum teste, build, comando Cargo contra candidato, script, benchmark ou runtime.
- **Limites:** não foi validado que metadata e o comando P292 produzem a mesma seleção, nem o novo sidecar/CycloneDX/atlas. P35 e Gate A00 permanecem pendentes.
