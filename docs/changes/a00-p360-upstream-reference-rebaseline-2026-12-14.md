# Registro de mudança — rebaseline upstream A00 (P360)

- **Data:** 14/12/2026.
- **Objetivo:** confirmar releases estáveis e atualizar os SHAs de branches móveis após P265/P282.
- **Fontes:** GitHub API pública; tags FIPS `.5.3`, Freenet `.2.177`, rust-libp2p `.57.1`; branches `master/main` comparadas aos SHAs registrados em P265/P290/P282.
- **Resultado:** tags e SHAs estáveis permanecem iguais. FIPS `master` avançou 3 commits e reverteu o ajuste de timeout pós-rekey, removendo `idle_rekey.rs`; Freenet `main` avançou 3 commits, dois de mensagens e um de geolocalização com consentimento por app; rust-libp2p `master` não mudou desde P282.
- **Arquivos afetados:** relatório P360, este registro, README, CHANGELOG, ETAPA-00, CANDIDATOS, MATRIZ e fichas FIPS/Freenet/rust-libp2p.
- **Verificação:** comparações de SHA e listas de commits/arquivos via GitHub API; `git diff --check`. Nenhum candidato foi executado.
- **Arquitetura:** sem mudança; snapshots, notas e seleção inalterados.
- **Limites:** conteúdo dos branches móveis não substitui os pins de release; P35/A00 seguem pendentes.
