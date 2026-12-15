# A00 P442 — instaladores Rust Linux preparados

Data: 15/12/2026. Os instaladores standalone Linux x86_64 das versões declaradas por FIPS e Freenet foram obtidos em diretório privado fora do repositório. Nenhum instalador foi executado.

| Perfil | Versão | Bytes | SHA-256 |
|---|---|---:|---|
| FIPS | 1.94.1 | 369.040.858 | `ea7866c5cab0d8c99e7416bcc5f9ecf0e122d396b85c7e7dee5669f10ee80194` |
| Freenet | 1.95.0 | 376.272.008 | `a47ac940abd12399d59ad15c877e7113fa35f2b9ec7e6a8a045d4fd8b9741dea` |

Os SHA-256 coincidem com os arquivos `.sha256` publicados em `static.rust-lang.org`. As assinaturas destacadas `.asc` passaram no `gpgv` com chaveiro isolado. O `VALIDSIG` identificou a chave primária `108F66205EAEB0AAA8DD5E1C85AB96E6FA1BE5FE`. A chave publicada em `static.rust-lang.org` e a do perfil Keybase indicado pelo Rust eram idênticas, inclusive em SHA-256.

## Proveniência e limites

- [Rust Forge — instaladores](https://forge.rust-lang.org/infra/other-installation-methods.html) e [arquivo de versões](https://forge.rust-lang.org/infra/archive-stable-version-installers.html) indicam os instaladores e a assinatura.
- [Chave publicada pelo Rust](https://static.rust-lang.org/rust-key.gpg.ascii) e [perfil Keybase indicado](https://keybase.io/rust) foram consultados por HTTPS. A comparação confirma a concordância dessas publicações. A confiança na identidade da chave ainda depende de uma referência independente aprovada pelo responsável.
- Os instaladores são os pacotes standalone completos. Componentes adicionais, alvos cruzados, ferramentas de teste e bibliotecas do sistema continuam a exigir inventário específico.
- A toolchain de execução do rust-libp2p permanece pendente. O mínimo declarado no manifesto é 1.88.0.
- As assinaturas foram verificadas offline com GnuPG 2.4.9. Nenhuma instalação, compilação ou execução dos candidatos ocorreu.

P35 e A00 permanecem pendentes. As entradas privadas precisam ser revalidadas ao transferir para uma bancada aprovada. [P439](A00-P439-PINNED-SOURCE-MEDIA-2026-12-15.md) · [P441](A00-P441-CARGO-INDEX-STAGING-2026-12-15.md).
