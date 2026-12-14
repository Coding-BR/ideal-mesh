# Registro de mudança — crosswalk dos build scripts rust-libp2p (P349)

- **Data:** 14/12/2026.
- **Objetivo:** ligar os entrypoints de build do perfil rust-libp2p Linux noise+quic aos pins de source registrados.
- **Resultado:** 195 archives registry rehashados contra P219; 28/28 entrypoints correspondem ao source pinado (25 byte a byte, três normalizados). O root e os 10 crates locais do workspace não acrescentam scripts. A comparação completa de ring continua com 106 membros pregenerated/ sem recibo de proveniência; P234 resolve a diferença de archive de aws-lc-sys com o submódulo fixado.
- **Integração:** CANDIDATOS.md agora registra os achados sem alterar nota ou seleção.
- **Consequência:** P35 deve fixar/registrar ambiente, wrappers Rust e seleção de builder AWS-LC; o checksum do archive ring e sua reprodução integral a partir do source são critérios separados. P35 e Gate A00 seguem pendentes.
- **Fontes:** [relatório P349](../analysis/A00-P349-RUST-LIBP2P-BUILD-SCRIPT-SOURCE-CROSSWALK-2026-12-14.md), [P233](../analysis/A00-P233-CARGO-UPSTREAM-CONTENT-COMPARISON-2026-12-13.md), [P234](../analysis/A00-P234-SUBMODULE-CARGO-ARCHIVE-RECONCILIATION-2026-12-13.md), [P345](../analysis/A00-P345-SERDE-BUILD-SCRIPT-PIN-COMPARISON-2026-12-14.md), [P348](../analysis/A00-P348-FREENET-NATIVE-ARCHIVE-FOLLOWUP-2026-12-14.md).
- **Verificações:** rehash estático dos archives P219, leitura de manifests/build paths, comparação por arquivo P233/P345 e revisão documental. Nenhum build, teste, script de candidato ou tráfego de validação.
- **Arquitetura:** sem mudança; nenhum código, dependência, snapshot ou ADR alterado. Gate A00 permanece pendente.
