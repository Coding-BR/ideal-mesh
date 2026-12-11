# A00 P39 — FFI transitiva rust-libp2p

O cruzamento dos manifests com o SBOM P25 confirma ring-resolver no Noise e ring em QUIC; rustls recebe aws-lc-rs e chega a aws-lc-sys. Os wrappers usam FFI/unsafe e têm implementações Send/Sync em tipos criptográficos. Isso identifica a superfície ativa, sem provar defeito ou segurança.

Relatório [P39](../analysis/A00-P39-RUST-LIBP2P-TRANSITIVE-FFI-MAP-2026-12-11.md). Contratos de ponteiro, aliasing, lifetime, concorrência, símbolos nativos e ABI ainda exigem revisão por função; libc também segue parcialmente sem análise. Sem execução, nota ou adoção; gate A00 pendente.
