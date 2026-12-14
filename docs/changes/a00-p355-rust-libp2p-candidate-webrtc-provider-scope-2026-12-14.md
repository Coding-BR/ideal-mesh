# Registro de mudança — escopo Rustls/WebRTC do candidato (P355)

- **Data:** 14/12/2026.
- **Objetivo:** verificar se o conflito de provider Rustls observado no harness WebRTC amplo também aparece no perfil mínimo P25 Noise+QUIC.
- **Escopo:** manifests e lockfile de rust-libp2p v0.57.1; SBOM nativo Linux P218; call site DTLS webrtc-rs 0.17.2; recontextualização de P350/P352/P353.
- **Interfaces e arquivos afetados:** relatório P355, ficha rust-libp2p, inventário de candidatos, Etapa 00, README e CHANGELOG; documentação A00 somente.
- **Resultado:** o harness amplo combina `aws-lc-rs` (TLS libp2p) e `ring` (DTLS) no Rustls 0.23 e chama o builder DTLS sem provider explícito. O SBOM do perfil mínimo não contém `webrtc`/`dtls`; P40 registra provider AWS-LC explícito para QUIC e usos separados de Ring. O achado P353 fica restrito ao harness amplo.
- **Riscos e limites:** não há árvore de features reproduzida nem runtime do candidato. O SBOM cobre normal/build e não representa dev; P350 pulou os testes do candidato. A política cripto/FIPS precisa ser revisada antes de corrigir o harness.
- **Verificação:** leitura estática e inspeção dos componentes do SBOM P218; nenhum build, teste, benchmark ou `cargo tree -e features` foi executado.
- **Arquitetura:** sem mudança de código, dependências, snapshot ou ADR. P292-LIB-03, P35 e Gate A00 continuam pendentes; sem nota ou adoção.
