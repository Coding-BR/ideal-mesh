# Registro P231 — conferência local de pins VCS

- **Objetivo:** conferir os commits/caminhos `.cargo_vcs_info.json` do P225 nos archives `.crate` que passaram por P219.
- **Implementação:** subcomando Rust `atlas cargo-sourcepins`, parser CSV existente e chamada a `tar -xOf` para leitura do membro fixo em stdout; não extrai arquivos ao disco nem executa pacotes.
- **Resultado:** 650/650 archives correspondem aos SHA-256 P219/P225; 643 metadata commit/path coincidem; sete archives sem metadata identificados; dez fontes workspace e três raízes conferidas com seus SBOMs.
- **Arquivos:** relatório P231, CSV/JSON, módulo Rust e atualizações de README, changelog, etapa/matriz A00 e continuidades P225/P230.
- **Verificações:** `cargo fmt --check` passou; compilação e geração no contêiner `rust:1.100.1-slim`; CSV comparado ao P225 (663/663, zero divergências); `git diff --check` antes do commit. `cargo test` não executado.
- **Limites:** o metadata VCS é fornecido pelo archive; não verifica commits contra árvores upstream nem autenticidade de publicação. Exige `tar` no host. Sem dependências novas ou mudança arquitetural/snapshot; Gate A00 pendente.
