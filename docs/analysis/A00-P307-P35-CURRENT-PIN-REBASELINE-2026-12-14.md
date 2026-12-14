# A00 P307 — pins atuais para a primeira rodada P35

Data: 14/12/2026. **Rechecagem documental das releases e dos workflows fixados; nenhuma execução de candidato.**

## P25 histórico e pins da rodada futura

P35 ainda identifica Freenet `v0.2.176`, que é o pin do SBOM histórico P25. Em 14/12, a release estável mais recente consultada era `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`; P217 já contém seu SBOM nativo Linux. FIPS `v0.5.3` e rust-libp2p `v0.57.1` continuam como releases estáveis mais recentes nos repositórios consultados, iguais aos pins P25/P292. [Freenet v0.2.177](https://github.com/freenet/freenet-core/releases/tag/v0.2.177) · [P217 — SBOM nativo](A00-P217-FREENET-NATIVE-LINUX-SBOM-REPRODUCIBLE-2026-12-13.md) · [FIPS v0.5.3](https://github.com/jmcorgan/fips/releases/tag/v0.5.3) · [rust-libp2p v0.57.1](https://github.com/libp2p/rust-libp2p/releases/tag/v0.57.1).

Comparei os workflows `ci.yml`, `cross-compile.yml` e `rust-toolchain.toml` nos commits Freenet `b1676a8` (`v0.2.176`) e `725d894` (`v0.2.177`). Os conjuntos de triples declarados coincidem: Linux GNU x86_64 como perfil P217; Linux musl x86_64/ARM64; macOS ARM64/x86_64; Windows x86_64; e WASM `wasm32-unknown-unknown`. Os blobs dos workflows mudaram, portanto essa coincidência de alvos não demonstra equivalência das etapas ou dos scripts. Para preparação futura, usar as fontes do commit `.177`, não reutilizar comandos ou fixtures de `.176` sem rechecagem. [Workflows no pin .177](https://github.com/freenet/freenet-core/tree/725d894a545d5c80abed12f53253413d800f336f/.github/workflows) · [Toolchain no pin .177](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/rust-toolchain.toml).

## Consequência para P35

A tabela P25 permanece como registro histórico da coleta de `v0.2.176`; ela não deve ser sobrescrita nem usada como pin atual da execução futura. A primeira rodada deve seguir os pins P292: FIPS `.5.3`, Freenet `.2.177` e rust-libp2p `.57.1`, todos em Linux x86_64 nativo. Para Freenet, a referência de dependências é P217, não o SBOM P25 de compilação cruzada Windows→Linux. A bancada P35 ainda não foi validada, não há teste/build local e o Gate A00 segue pendente.
