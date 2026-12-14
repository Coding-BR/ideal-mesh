# Registro de mudança — contrato proposto sidecar Cargo v1 (P325)

- **Data:** 14/12/2026.
- **Escopo:** proposta documental para conectar seleção Cargo workspace, features por Package ID, edges/declarations tipadas e BOMs CycloneDX.
- **Base:** requisitos P315/P318/P319/P321/P322/P323/P324 e leitura estática de sbom.rs, dependency_atlas.rs, README, SECURITY, ADRs e snapshot v0.9.
- **Resultado:** estrutura v1 proposta com seleção, hashes, roots/BOMs, packages, edges e declarações preservadas; invariantes de determinismo, crosswalk e projeção CycloneDX definidos.
- **Pendências:** origem exata de features workspace/exclusion/dev, semver Cargo, cfg/rustflags, CLI multi-root, schema formal e fixtures. Gate A00 bloqueia implementação.
- **Arquitetura e snapshots:** nenhum código, dependência, ADR, seleção, snapshot ou arquitetura de produto alterado.
- **Verificações:** leitura estática; git diff --check passou; sem build/teste.
