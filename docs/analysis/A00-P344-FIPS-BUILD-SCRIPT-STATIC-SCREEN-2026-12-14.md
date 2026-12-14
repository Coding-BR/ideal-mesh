# A00 P344 — triagem estática dos scripts de build FIPS

Data: 14/12/2026. **Leitura de manifests e arquivos `.crate` locais; nenhum script, candidato, build, teste ou conexão foi executado.**

## Objetivo, escopo, riscos e aceite

- **Objetivo:** avançar a lacuna de scripts transitivos indicada em P310/P311 e verificar quais entradas de build existem no closure FIPS P218.
- **Escopo:** 302 componentes Cargo do SBOM FIPS `v0.5.3`, alvo Linux x86_64 GNU; manifests e entrypoints de build script nos archives locais.
- **Risco:** inferir segurança ou ausência de efeitos externos a partir de uma busca textual, ou tratar checksum do registry como comparação independente com o source upstream.
- **Aceite:** enumerar os entrypoints, comprovar a identidade dos archives consultados com P219, apontar efeitos visíveis e registrar limites de source provenance. Não é aceite de segurança nem de P35.

## Método

Foram lidos os 302 purls de `A00-P218-FIPS-V0.5.3-LINUX-DEFAULT.cdx.json`. Para cada archive local, o SHA-256 foi comparado com o checksum Cargo registrado em P219. Os `Cargo.toml` foram lidos do archive sem extração no disco ou execução. A triagem textual procurou APIs/nomes de rede (`reqwest`, `ureq`, `curl`, `wget`, `TcpStream`, `UdpSocket`, `download`, `http::`, `https::`, `git clone`), lançamento de subprocessos (`Command::new`, `process::Command`), ferramentas nativas e chamadas de escrita em arquivo. Essa busca é triagem, não análise semântica completa.

## Evidência e resultado

- Os **302/302** archives locais consultados coincidem com os hashes de lockfile/P219.
- Os manifests e arquivos do closure contêm **43 entrypoints** de build script: 41 aparecem no índice por arquivo de P233; `serde@1.0.229/build.rs` e `serde_core@1.0.229/build.rs` foram obtidos diretamente dos archives porque P233 marcou ambos `cargo-package-failed`. P233 registra que `cargo package` não conseguiu resolver dependências exatas yanked (`serde_core@1.0.229` e `serde_derive@1.0.229`). P345 comparou os dois arquivos ao source pinado e P346 confirma correspondência source/archive de 43/43 entrypoints; o restante dos crates não está integralmente reconciliado. [P219](A00-P219-CARGO-ARCHIVE-CHECKSUM-VERIFICATION-2026-12-13.md) · [P233](A00-P233-CARGO-UPSTREAM-CONTENT-COMPARISON-2026-12-13.md) · [P245](A00-P245-CARGO-LOCK-AND-YANKED-RESOLUTION-TRIAGE-2026-12-13.md) · [P345](A00-P345-SERDE-BUILD-SCRIPT-PIN-COMPARISON-2026-12-14.md) · [P346](A00-P346-FIPS-BUILD-SCRIPT-SOURCE-CROSSWALK-2026-12-14.md).
- A busca textual encontrou **0** ocorrências das assinaturas de rede enumeradas, **17** entrypoints com referências às APIs de criação de subprocesso, **5** com referências a `pkg_config`, `cc::Build` ou `bindgen::Builder`, e **9** com APIs de escrita/cópia. Esses números não dizem quais ramos condicionais são tomados numa compilação real. A documentação Cargo orienta build scripts a gravarem em `OUT_DIR`, mas essa triagem não prova que cada script respeite a regra em todos os caminhos. [Build scripts Cargo](https://doc.rust-lang.org/cargo/reference/build-scripts.html#outputs-of-the-build-script).
- **Sete** scripts contêm referência a `RUSTC_WRAPPER`; os subprocessos de `rustc` e wrappers dependem da configuração efetiva do host. Cargo define o wrapper como executável externo e passa o `rustc` como primeiro argumento; P35 precisa registrar os valores/configuração efetivos de `RUSTC`, `RUSTC_WRAPPER` e `RUSTC_WORKSPACE_WRAPPER`, ou demonstrar que não estão definidos. [Configuração do wrapper Cargo](https://doc.rust-lang.org/cargo/reference/config.html#buildrustc-wrapper).
- `serde` e `serde_core` consultam a versão de `rustc` e geram `private.rs`; esses scripts agora estão no inventário, mas continuam com o limite de source comparison acima. `tun@0.8.14` contém um bloco `#[cfg(target_os = "windows")]` que chama `cargo metadata`, grava `build.log` e copia Wintun para o target dir; esse bloco é excluído quando o build script é compilado para host Linux. `ring@0.17.14` usa assembly pré-gerado no archive Linux x86_64 conforme P242.

## Consequência para P35

A triagem não encontrou assinatura direta de rede nos scripts examinados, mas subprocessos e wrappers continuam sob controle do ambiente; `CARGO_NET_OFFLINE=true` não é sandbox para esses processos. O recibo P35 deve registrar wrappers e configuração Cargo, `RUSTC`/toolchain e `CARGO_TARGET_DIR`, manter a árvore/cache isoladas e preservar a regra de egress verificável antes de qualquer execução. O SBOM P218 é grafo normal/build, não uma lista de unidades observadas por build real.

P35 continua **não aceito** até haver laboratório com bloqueio de egress e telemetria verificáveis. P346 fecha somente o crosswalk dos entrypoints; P233 ainda não reconciliou integralmente os crates com diferenças/falhas de empacotamento. Não houve alteração de código, dependência, snapshot, ADR ou arquitetura; Gate A00 permanece pendente.
