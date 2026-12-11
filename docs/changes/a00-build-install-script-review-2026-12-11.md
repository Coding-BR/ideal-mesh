# A00 P27 — pré-revisão de build/install

Data: 11/12/2026.

A triagem estática catalogou alvos `custom-build` associados aos três perfis P25: 44 FIPS, 56 Freenet e 28 rust-libp2p. A leitura da raiz confirma chamadas Git/env no build do FIPS e Freenet; a revisão dos scripts transitivos segue pendente. O instalador FIPS exige root e altera serviços/configuração.

No bootstrap shell Freenet, quando OpenSSL 3 não existe, o script avisa e continua após checksum sem validar a assinatura Ed25519 do manifest. O updater Rust tem política separada e fail-closed. Relatório P27 detalha escopo e referências. Nenhum build/teste/instalação executado; sem mudança arquitetural, gate A00 pendente.
