# Registro P218 — SBOMs nativos Linux dos comparadores

- **Mudança:** gerados SBOMs CycloneDX 1.6 para FIPS `v0.5.3` e rust-libp2p `v0.57.1` em host/alvo Linux, com o comando Rust versionado em P217.
- **Resultados:** FIPS: 303 nós, 700 arestas, 40 diretas. rust-libp2p Noise+QUIC sem defaults: 206 nós, 496 arestas, 14 diretas. P25 permanece como snapshot histórico Windows→Linux.
- **Correção documental:** no tag FIPS auditado, o manifest de `fips-mesh` é o `Cargo.toml` na raiz; P25 indicava `fips/Cargo.toml`.
- **Verificações:** clones limpos nos SHAs P25; geração Cargo offline/locked; dois JSONs validados pelo CycloneDX CLI 0.33.1. Nenhum teste ou build de candidato foi executado.
- **Arquivos/índices:** SBOMs P218, relatório P218, P25, README, CHANGELOG, `docs/audit/ETAPA-00.md`, `CANDIDATOS.md`, `MATRIZ.md`, fichas FIPS/rust-libp2p e este registro.
- **Limites:** inventário licenças/notices, demais versões/perfis e gate A00 continuam parciais; nenhuma pontuação ou seleção muda.
