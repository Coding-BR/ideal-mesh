# A00 P311 — build scripts nativos do perfil FIPS Linux

Data: 14/12/2026. **Leitura estática do perfil x86_64-unknown-linux-gnu em FIPS v0.5.3 (f4a5b4a8e61e340e6be7551608109a5c399f8353); nenhum build, script ou teste foi executado.**

## Objetivo, escopo, riscos e aceite

- **Objetivo:** fechar a lacuna P310 sobre scripts de build transitivos que exigem compilador C, headers ou biblioteca Clang.
- **Escopo:** grafo CycloneDX P218; fontes pinadas/archives verificados em P219, P231 e P233; scripts de rustables, libdbus-sys, ring e secp256k1-sys. A revisão acompanha esses caminhos nativos, não declara seguros todos os scripts do grafo.
- **Interfaces afetadas:** plano P292, matriz P35, ficha FIPS, Etapa 00, inventário de candidatos, README e CHANGELOG. Sem alteração de código, snapshot, arquitetura, dependência ou decisão de adoção.
- **Risco principal:** rustables executa bindgen durante a compilação e precisa de libclang e headers UAPI Linux. Um cache Cargo offline sem esses componentes pode falhar antes de compilar o candidato.
- **Aceite:** registrar os pré-requisitos transitivos e manter P35 fechado até o host e isolamento serem aceitos.

## Evidência estática

### Caminho do SBOM e geração bindgen

O SBOM P218, gerado para o alvo Linux nativo e incluindo arestas normal/build, contém o caminho fips-mesh → rustables 0.8.8 → bindgen 0.72.1 → clang-sys 1.9.1. A dependência rustables está ativa no perfil, não apenas no lockfile.

O build.rs do archive rustables 0.8.8 chama bindgen::Builder, lê include/wrapper.h e grava sys.rs em OUT_DIR. O wrapper inclui linux/netlink.h, linux/netfilter/nfnetlink.h e linux/netfilter/nf_tables.h. Portanto, o host Linux precisa expor esses headers UAPI ao Clang. [Build script rustables 0.8.8](https://docs.rs/crate/rustables/0.8.8/source/build.rs) · [wrapper.h](https://docs.rs/crate/rustables/0.8.8/source/include/wrapper.h) · [P218 — SBOM](A00-P218-NATIVE-LINUX-SBOMS-FIPS-LIBP2P-2026-12-13.md) · [P233 — comparação archive/source](A00-P233-CARGO-UPSTREAM-CONTENT-COMPARISON-2026-12-13.md).

O manifest publicado de bindgen 0.72.1 ativa runtime por padrão, e runtime ativa clang-sys/runtime; o pacote usa a API clang_11_0. O modo runtime carrega a biblioteca compartilhada libclang, então o laboratório precisa ter uma versão compatível instalada e encontrável pelo mecanismo de clang-sys. A etapa exige libclang; não demonstra que o executável clang seja chamado. [Manifest bindgen 0.72.1](https://docs.rs/crate/bindgen/0.72.1/source/Cargo.toml) · [clang-sys 1.9.1](https://docs.rs/crate/clang-sys/1.9.1).

### Outros scripts nativos no caminho

- libdbus-sys 0.2.7 usa pkg-config para exigir dbus-1 >= 1.6 quando o recurso vendored não está ativo. O perfil P218 inclui o caminho bluer → dbus → libdbus-sys; a CI instala libdbus-1-dev. O laboratório deve preparar pkg-config e arquivos de desenvolvimento da DBus.
- secp256k1-sys 0.10.1 compila fontes C incluídas no próprio archive via crate cc. ring 0.17.14 também compila C via cc. Logo, ambos requerem compilador e linker nativos.
- Para o archive Cargo de ring no pin P218, P233 compara os arquivos ao source pinado e P242 identifica os arquivos pregenerated/. O build script seleciona o assembly pré-gerado quando a raiz do crate não contém .git; no Linux x86_64 o formato é ELF, sem NASM. Nesse caminho de archive, Perl também não é requerido. Isso depende do uso do pacote do registry e da variável RING_PREGENERATE_ASM não forçar outro modo. [Scripts ring e secp256k1-sys](https://github.com/briansmith/ring/blob/2723abbca9e83347d82b056d5b239c6604f786df/build.rs) · [script secp256k1-sys](https://github.com/rust-bitcoin/rust-secp256k1/blob/ba04d92eeed3339a30d638082ca0175c405ccff0/secp256k1-sys/build.rs) · [libdbus-sys](https://github.com/diwic/dbus-rs/blob/3ead70d4603d082acde878d716a2b70cebcee2e5/libdbus-sys/build.rs) · [P242 — ring pregenerated](A00-P242-RING-0.17.14-PUBLICATION-PATH-2026-12-13.md).

## Consequência para P35

A preparação do futuro host P35 deve registrar, para a distribuição Linux escolhida:

1. Rust 1.94.1, checkout Git raiz preservado e cache Cargo completo para --frozen/offline;
2. compilador C e linker compatíveis com cc;
3. pkg-config, DBus de desenvolvimento com dbus-1 >= 1.6;
4. libclang compartilhado compatível com bindgen 0.72.1, com caminho verificável;
5. headers UAPI Linux citados pelo wrapper.h visíveis ao Clang.

O mapeamento para nomes de pacotes do SO deve ser feito depois de escolher a imagem/distribuição e validado antes do corte de rede. O workflow consultado instala explicitamente DBus e, no job de pacote, nftables; isso não prova quais componentes já existem na imagem GitHub-hosted nem que estejam no host P35. nft não é requisito demonstrado para a invocação de compilação proposta em P310.

O comando CARGO_NET_OFFLINE=true cargo build --release --bins --examples --frozen permanece apenas uma proposta para P35. Flags Cargo offline não impedem efeitos ou acesso à rede de build scripts de dependências. P344 enumera e faz triagem textual dos 43 entrypoints do closure P218; não encontrou assinatura direta de rede na busca, mas 17 scripts têm referências a APIs de processo e sete referenciam RUSTC_WRAPPER. P345/P346 reconciliam source/archive dos 43 arquivos de entrypoint; isso não é revisão semântica de segurança nem compara integralmente todos os arquivos dos crates. P35 continua pendente. [P344](A00-P344-FIPS-BUILD-SCRIPT-STATIC-SCREEN-2026-12-14.md) · [P345](A00-P345-SERDE-BUILD-SCRIPT-PIN-COMPARISON-2026-12-14.md) · [P346](A00-P346-FIPS-BUILD-SCRIPT-SOURCE-CROSSWALK-2026-12-14.md).

## Estado

P35 segue sem host aceito; build, testes, candidato e comparativo não executados; matriz N/D; Gate A00 PENDENTE. Nenhuma seleção ou mudança de arquitetura. Revisão humana ainda obrigatória.
