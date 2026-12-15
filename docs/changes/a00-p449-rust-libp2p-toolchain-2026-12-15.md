# Registro A00 P449 — toolchain proposta para rust-libp2p

Data: 15/12/2026.

- **Objetivo:** fixar uma versão técnica provisória de Rust para preparar a mídia rust-libp2p de P35.
- **Escopo:** ler os manifests dos archives Cargo P440 e dos membros locais no pin P292, conferir a configuração CI upstream e verificar o instalador oficial escolhido.
- **Riscos:** declarações `rust-version` podem estar ausentes ou incompletas. A versão observada na configuração CI não demonstra sucesso do perfil P292.
- **Interfaces:** manifesto de evidência e mídia privada. Nenhum candidato ou instalador será executado.
- **Aceite:** registrar a versão, a justificativa, os limites da leitura estática e a assinatura e o hash do instalador.
- **Arquitetura:** sem mudança de arquitetura, snapshots ou seleção de candidato.

## Resultado

O pin upstream lista Rust 1.93.1 no Clippy. A leitura de 623 archives e 11 pacotes locais encontrou máximo declarado de 1.88.0. O instalador 1.93.1 foi baixado, verificado por assinatura e hash e incorporado a uma nova cópia inventariada da mídia rust-libp2p. [Evidência](../analysis/A00-P449-RUST-LIBP2P-TOOLCHAIN-SELECTION-2026-12-15.md) · [Manifesto](../analysis/sbom/A00-P449-RUST-LIBP2P-LOCK-MSRV-2026-12-15.json).

A versão é provisória. A bancada e o build continuam pendentes.
