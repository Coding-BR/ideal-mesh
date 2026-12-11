# A00 P29 — leitura de toolchains nativas

Leitura estática de oito crates prioritárias refinou os requisitos de host dos perfis P25: Bindgen/libclang e D-Bus/pkg-config no FIPS; compilação C, jemalloc/configure/make e seleções condicionais de Zstd/LZMA no Freenet; CMake/C para AWS-LC e fontes pré-geradas de assembly no libp2p. Os caminhos dependem de alvo, feature e ambiente e não foram executados.

Relatório [P29](../analysis/A00-P29-NATIVE-BUILD-TOOLCHAINS-2026-12-11.md). Sem build, testes, instalação, adoção ou mudança arquitetural; gate A00 continua pendente.
