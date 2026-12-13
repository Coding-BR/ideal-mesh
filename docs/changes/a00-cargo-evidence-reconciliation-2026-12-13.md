# Registro P230 — reconciliação de evidências Cargo

- **Objetivo:** tornar reproduzível o cruzamento entre os CycloneDX P217/P218, verificação de archives P219 e inventário de caminhos legais P220.
- **Escopo:** subcomando Rust `atlas cargo-evidence`; CSV por associação pacote/perfil e resumo JSON com hashes de insumos e saída.
- **Resultado:** 912 associações cobertas; 899 hashes registry conferidos contra lockfile, CycloneDX e P220; dez crates workspace e três raízes classificadas sem archive. Zero divergências na comparação independente de P219/P220.
- **Arquivos:** relatório P230, CSV e resumo em `docs/analysis/sbom/`, CLI/gerador Rust, índices README/CHANGELOG, matriz, etapa A00 e continuidade do atlas.
- **Verificações:** `cargo fmt --check` passou; compilação e geração em `rust:1.100.1-slim`; CSV exportado comparado campo a campo com os 909 registros P219 e 912 P220; `git diff --check` antes do commit. `cargo test` não executado.
- **Limites:** não deriva pins VCS, normalização de repositório ou package paths do P225; não emite conclusão jurídica. Sem dependências novas ou mudança de arquitetura/snapshot; Gate A00 pendente.
