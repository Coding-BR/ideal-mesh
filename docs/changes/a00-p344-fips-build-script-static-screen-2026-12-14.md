# Registro de mudança — triagem dos scripts de build FIPS (P344)

- **Data:** 14/12/2026.
- **Objetivo:** inventariar os entrypoints de build script no closure FIPS P218 e registrar efeitos visíveis antes de P35.
- **Escopo:** 302 componentes Cargo do perfil FIPS `v0.5.3` Linux x86_64 GNU; manifests e archives `.crate` locais.
- **Resultado:** 302/302 archives coincidem com P219; 43 entrypoints foram identificados. P233 lista 41; `serde` e `serde_core` tiveram `cargo package` bloqueado por dependências yanked, de modo que os archives têm hash verificado mas seus conteúdos ainda não foram reconciliados ao source. A triagem de texto encontrou 0 assinatura direta de rede na lista consultada, 17 entrypoints com referências a APIs de processo e 7 referências a `RUSTC_WRAPPER`.
- **Decisão:** P35 segue sem aceite; registrar/pinar o wrapper e demais ferramentas do host. Busca textual não é prova de segurança, ausência de rede ou compatibilidade de build.
- **Fontes:** [relatório P344](../analysis/A00-P344-FIPS-BUILD-SCRIPT-STATIC-SCREEN-2026-12-14.md), [Cargo Book — build scripts](https://doc.rust-lang.org/cargo/reference/build-scripts.html#outputs-of-the-build-script), [Cargo Book — rustc wrapper](https://doc.rust-lang.org/cargo/reference/config.html#buildrustc-wrapper), [P219](../analysis/A00-P219-CARGO-ARCHIVE-CHECKSUM-VERIFICATION-2026-12-13.md), [P233](../analysis/A00-P233-CARGO-UPSTREAM-CONTENT-COMPARISON-2026-12-13.md).
- **Verificações:** leitura read-only dos manifests e `tar -xOf` dos arquivos `.crate`; hashes comparados aos registros P219; `git diff --check`. Sem execução de scripts, candidato, build, teste ou tráfego.
- **Arquitetura:** sem mudança; sem código, dependência, snapshot ou ADR. Gate A00 permanece pendente.
