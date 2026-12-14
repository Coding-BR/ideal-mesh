# A00 P347 — crosswalk source/archive dos build scripts Freenet

Data: 14/12/2026. **Reconciliação documental e leitura estática; nenhum build script, candidato ou teste foi executado.**

## Objetivo, escopo, risco e aceite

- **Objetivo:** conferir a proveniência dos entrypoints de build das dependências do perfil Freenet Linux `v0.2.177` e atualizar a revisão P35 do pin atual.
- **Escopo:** commit `725d894a545d5c80abed12f53253413d800f336f`, manifesto raiz `crates/core/Cargo.toml`, grafo normal/build de P217, archives registrados em P219, comparação por arquivo P233 e quatro scripts fora do índice P233. O `build.rs` do pacote raiz foi lido separadamente no mesmo commit.
- **Risco:** tratar um `build.rs` correspondente como prova de identidade do crate, ausência de efeitos em execução ou aceitação do laboratório P35.
- **Aceite:** identificar os entrypoints nos manifests dos 402 archives, verificar sua origem no pin correspondente e delimitar os efeitos estáticos visíveis. O crosswalk dos 55 scripts de dependências foi fechado; a comparação integral de alguns crates e o aceite de P35 continuam separados.

## Método e crosswalk

P217 fixa Freenet `v0.2.177` no commit acima e fornece o perfil Linux x86_64 com dependências normais/build. P219 contém 402 purls externos para esse perfil e registra hashes dos archives coincidentes com o lockfile. Os manifests Cargo foram lidos dentro dos archives para localizar a configuração `package.build` e o entrypoint ativo; nenhum arquivo foi extraído para o checkout nem executado.

| Evidência | Quantidade | Resultado |
| --- | ---: | --- |
| Archives externos do perfil P217 registrados em P219 | 402 | P219 registra correspondência de hash para 402/402 |
| Entrypoints `build.rs` das dependências, obtidos dos manifests | 55 | inventário completo no escopo P217 normal/build |
| Entrypoints presentes no índice por arquivo P233 | 51 | 49 byte a byte; 2 após normalização CRLF/LF (`generic-array`, `mime_guess`) |
| Entrypoints ausentes do índice P233 | 4 | `object` e `redb` comparados byte a byte; `serde` e `serde_core` coincidem após normalização LF |
| Crosswalk de build scripts das dependências | **55/55** | todos correspondem ao source indicado pelo metadata VCS pinado |

P231 fixa `object@0.39.1` no commit `e5ffee99b041b9fe12b9b203da587fccecdd72a1` e `redb@4.3.0` no commit `2de02fa48d1b8e265f388ea90151bf86f452e562`. Os archives locais de ambos coincidem com P219; seus `build.rs` foram comparados byte a byte aos arquivos [object](https://github.com/gimli-rs/object/blob/e5ffee99b041b9fe12b9b203da587fccecdd72a1/build.rs) e [redb](https://github.com/cberner/redb/blob/2de02fa48d1b8e265f388ea90151bf86f452e562/build.rs) nos commits fixados. P345 já compara os scripts de [`serde`](https://github.com/serde-rs/serde/blob/7fc3b4c30c94f73a96ebd1553f2b090d928fc3a8/serde/build.rs) e [`serde_core`](https://github.com/serde-rs/serde/blob/7fc3b4c30c94f73a96ebd1553f2b090d928fc3a8/serde_core/build.rs) ao mesmo commit VCS e encontra conteúdo idêntico após normalizar LF.

Os quatro casos ausentes continuam `cargo-package-failed` no status agregado P233. Para `object` e `redb`, a falha vem de dependências locais de workspace sem requisito de versão; para `serde` e `serde_core`, vem de dependências exatas yanked. A comparação direta fecha somente seus scripts. P233 também apontou diferenças de membros em `lzma-sys`, `ring`, `tikv-jemalloc-sys` e `zstd-sys`: P234 depois reproduziu byte a byte os três archives com submódulos fixados; P235/P242 deixam os 106 membros `pregenerated/` de `ring` sem reprodução a partir do commit limpo. [P217](A00-P217-FREENET-NATIVE-LINUX-SBOM-REPRODUCIBLE-2026-12-13.md) · [P219](A00-P219-CARGO-ARCHIVE-CHECKSUM-VERIFICATION-2026-12-13.md) · [P231](A00-P231-CARGO-ARCHIVE-SOURCE-PINS-2026-12-13.md) · [P233](A00-P233-CARGO-UPSTREAM-CONTENT-COMPARISON-2026-12-13.md) · [P234](A00-P234-SUBMODULE-CARGO-ARCHIVE-RECONCILIATION-2026-12-13.md) · [P235](A00-P235-RESIDUAL-CARGO-ARCHIVE-MEMBERSHIP-2026-12-13.md) · [P242](A00-P242-RING-0.17.14-PUBLICATION-PATH-2026-12-13.md) · [P345](A00-P345-SERDE-BUILD-SCRIPT-PIN-COMPARISON-2026-12-14.md).

## Leitura estática para P35

Além dos 55 scripts de dependências, o pacote raiz tem [`crates/core/build.rs`](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/build.rs) e módulos locais `build/git_watch.rs`, `build/vcs_info.rs` e `build/version_floor.rs`. O script raiz registra hash/estado Git e versão mínima compatível. Se não há overrides nem metadata `.cargo_vcs_info.json`, chama Git para `rev-parse` e `status --porcelain`; também consulta Git para definir caminhos monitorados. A variável `FREENET_GIT_COMMIT_HASH` pode sobrepor o hash, `FREENET_GIT_IS_DIRTY` o estado, e `FREENET_MIN_COMPATIBLE_VERSION` o piso. `SOURCE_DATE_EPOCH` fixa `BUILD_TIMESTAMP`; quando ausente ou vazio, o script usa o relógio atual. Para reprodutibilidade, o recibo P35 deve registrar os valores efetivos e fixar o epoch, além de preservar `.git` ou declarar os overrides deliberados.

Na busca textual dos 55 scripts de dependências, não apareceram as assinaturas `reqwest`, `ureq`, `curl`, `wget`, `TcpStream`, `UdpSocket`, `download`, `http::`, `https::` ou `git clone`. Vinte e um arquivos mencionam `Command::new`/`process::Command` e seis mencionam `RUSTC_WRAPPER` ou `RUSTC_WORKSPACE_WRAPPER`. A busca é lexical: não avalia ramos condicionais, wrappers, subprocessos indiretos nem a rede de ferramentas externas.

Os caminhos de ferramentas precisam constar no recibo. `tikv-jemalloc-sys` copia fontes/configuração para `OUT_DIR` e chama `sh configure`/`make`; `JEMALLOC_OVERRIDE` pode selecionar biblioteca externa e `JEMALLOC_SYS_RUN_JEMALLOC_TESTS` habilita etapas adicionais `make tests`/`make check`. `freenet-stdlib` só regenera FlatBuffers quando `FREENET_REGEN_FLATBUFFERS` está definido; a rota valida `flatc` e chama `flatc`/`cargo fmt`. No padrão, mantenha essa variável ausente. Cranelift aceita `ISLE_SOURCE_DIR`, que pode alterar a localização de escrita. Seis scripts mencionam wrappers Rust; registre-os ou confirme que estão vazios. P234 fecha a diferença de membros nos archives de jemalloc, lzma e zstd quando os submódulos pinados são incluídos; para `ring`, a proveniência dos 106 membros `pregenerated/` do `.crate` permanece aberta, conforme P348.

## Limites e decisão

O crosswalk fecha a correspondência dos 55 entrypoints de dependências, não os outros membros dos crates, o comportamento dinâmico de scripts e subprocessos, nem os unit builds realmente executados por Cargo. A ausência das assinaturas de rede não demonstra operação offline. O `build.rs` do root é source do commit Freenet diretamente, não um arquivo de archive Cargo. Nenhum build, teste, script de candidato, instalador, benchmark ou tráfego de validação foi executado.

P35 continua **não aceito** até haver laboratório descartável e política de egress demonstráveis. Além dos toolchains/overrides já listados na matriz, controlar `SOURCE_DATE_EPOCH`, `FREENET_GIT_COMMIT_HASH`, `FREENET_GIT_IS_DIRTY`, `FREENET_MIN_COMPATIBLE_VERSION` e `ISLE_SOURCE_DIR`; manter a regeneração FlatBuffers opt-in ausente no perfil padrão. Sem mudança de código, dependência, snapshot, ADR ou arquitetura. Gate A00 permanece pendente. [Matriz P35](A00-P35-LAB-HOST-TARGET-MATRIX-2026-12-11.md) · [Plano P292](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md) · [P34](A00-P34-BUILD-SUBPROCESS-INVENTORY-2026-12-11.md) · [P36](A00-P36-NATIVE-HELPER-SOURCE-REVIEW-2026-12-11.md).
