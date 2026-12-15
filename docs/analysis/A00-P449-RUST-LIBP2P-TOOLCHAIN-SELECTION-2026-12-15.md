# A00 P449 — toolchain proposta para rust-libp2p

Data: 15/12/2026. Para preparar a mídia P35, a proposta técnica fixa Rust `1.93.1` em `x86_64-unknown-linux-gnu`. A escolha permanece sujeita à revisão do plano de bancada e à compilação autorizada.

## Evidência

- No pin `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`, o [workflow CI](https://github.com/libp2p/rust-libp2p/blob/2fed78f074af91e0c7440eedd08b8f898ad4a3fe/.github/workflows/ci.yml) lista `1.93.1` no job Clippy. O job usa `--all-targets --all-features`; a configuração fornece uma referência de versão e não comprova o perfil P292.
- O workspace declara Rust mínimo `1.88.0`. Os 11 pacotes locais do perfil foram conferidos no pin. Dez herdam a versão do workspace e `libp2p-identity` a declara explicitamente.
- Foram lidos os `Cargo.toml` normalizados dos 623 archives registry do lock P440, após conferência dos hashes. Desses, 445 declaram `rust-version` e 178 não declaram. O maior valor observado foi `1.88.0`.
- Dos 195 archives registry presentes no perfil P218, 146 declaram `rust-version` e 49 não declaram. A ausência de declaração impede concluir compatibilidade apenas por essa leitura.

O [manifesto da leitura](sbom/A00-P449-RUST-LIBP2P-LOCK-MSRV-2026-12-15.json) registra nome, versão, hash e declaração de cada archive. `activeP218` identifica os componentes listados no SBOM do perfil. O hash Git do workflow vincula a referência de CI ao pin.

## Mídia e limites

O instalador oficial Linux `1.93.1` tem 374.862.018 bytes e SHA-256 `fa99eb4e823fdeb8ee25e486c7973b4803013ac68c64e8f74880da788db9739c`. A assinatura passou no `gpgv` com a chave Rust registrada em P442. O arquivo foi copiado para uma nova árvore privada e seu inventário P438 foi verificado.

O SHA-256 do novo inventário é `0e315d1427ad6ee16f323012a2503a573f4eff6145cb2fb3c7f065a23a838fb8`. A cópia preservou os arquivos da árvore P448 e acrescentou cinco arquivos Rust. A [documentação de instalação Rust](https://forge.rust-lang.org/other-installation-methods.html) descreve a verificação dos instaladores.

A compatibilidade real, a resolução offline e os testes do perfil continuam pendentes. Nenhum instalador ou candidato foi executado. P35 e Gate A00 permanecem sem aceite. [P448](A00-P448-PROFILE-MEDIA-ASSEMBLY-2026-12-15.md) · [P427](A00-P427-P35-PRIVATE-HYPERV-LAB-PROPOSAL-2026-12-15.md).
