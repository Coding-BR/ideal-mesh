# A00 P441 — índices Cargo preparados para P35

Data: 15/12/2026. Os arquivos de índice locais de crates.io correspondentes aos locks P440 foram copiados para a mídia privada. Nenhum comando Cargo foi executado nos candidatos.

| Perfil | Entradas do lock conferidas | Arquivos de índice distintos | Bytes com config |
|---|---:|---:|---:|
| FIPS | 448 | 409 | 24.043.108 |
| Freenet | 858 | 737 | 53.880.418 |
| rust-libp2p | 623 | 563 | 37.373.329 |

Os totais de bytes incluem `config.json`. A conferência comparou nome, versão e `cksum` do registro local ao lock. Cada arquivo copiado foi conferido por SHA-256 contra a origem local. A configuração local declarava `https://static.crates.io/crates` e `https://crates.io`. Não houve registros ausentes ou divergentes.

## Inventários atualizados

| Perfil | SHA-256 do inventário P438 |
|---|---|
| FIPS | `4ef33c62dfeca1039df831cfb45a75af2dcb963eb68cd96dd189faffe351c17e` |
| Freenet | `392e685eb22e15a7ae450497dbf6c2d515ee240adebb804289aa2ff6e2ff03fa` |
| rust-libp2p | `d36c72523420064362e88f1b78fe0b21e345e685ab64d4409e843b3622595ce7` |

Os três diretórios passaram na verificação de integridade P438 após a cópia. O formato do cache de índice é interno ao Cargo e sua compatibilidade com cada toolchain ainda precisa ser testada. Os arquivos de índice contêm outros registros além dos selecionados. A comparação de `cksum` não autentica os metadados de dependências nem a origem do índice.

Faltam validação independente de proveniência, toolchains e ferramentas nativas, imagem de sistema verificada e ensaio de resolução offline na bancada aprovada. P35 e A00 permanecem pendentes. Consulte [P440](A00-P440-LOCAL-CARGO-CACHE-2026-12-15.md) e [P427](A00-P427-P35-PRIVATE-HYPERV-LAB-PROPOSAL-2026-12-15.md).
