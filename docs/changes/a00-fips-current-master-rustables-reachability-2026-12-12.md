# A00 P194 — alcance de `rustables` no FIPS `master`

- **Objetivo e escopo:** conferir se o achado P148 sobre `rustables::Batch` continua no grafo do branch padrão FIPS observado em `f89d36765d0e2acf028aea2e5a82481036c13052`.
- **Mudança:** criado o relatório [A00-P194](../analysis/A00-P194-FIPS-MASTER-RUSTABLES-REACHABILITY-RECHECK-2026-12-12.md), com leitura estática do `Cargo.lock` e manifests do workspace `0.6.0-dev`.
- **Efeito:** o grafo travado atual não contém `rustables`; o daemon lista `rtnetlink` e crates `netlink-*`. P148 permanece aplicável ao FIPS `v0.5.3`/`rustables 0.8.8`; o caminho Netlink atual não foi revisado e não recebe aprovação por esta checagem.
- **Limites:** sem checkout, build, testes, Miri, execução, pontuação ou adoção. Gate A00 continua pendente; sem mudança de arquitetura.
- **Arquivos/índices:** relatório P194, este registro, `CHANGELOG.md`, `docs/audit/ETAPA-00.md`, `docs/audit/MATRIZ.md`, `docs/audit/CANDIDATOS.md` e `docs/audit/FICHA-FIPS.md`.
