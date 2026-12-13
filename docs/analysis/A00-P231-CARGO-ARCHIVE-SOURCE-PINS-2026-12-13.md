# A00 P231 — conferência dos pins VCS nos archives Cargo

Data: 13/12/2026. Estado: metadata de source dos archives comparado com P219/P225.

## Objetivo e método

P231 verifica a cadeia local que produziu os campos `source_commit` e `source_package_path` do atlas P225. O comando Rust `atlas cargo-sourcepins` recebe os três CycloneDX, os registros P219, os nós P225 e o diretório de `.crate` já baixados. Para cada archive registry, recalcula SHA-256 e exige concordância com os hashes P219 e P225 antes de ler o membro fixo `<nome>-<versão>/.cargo_vcs_info.json` com `tar -xOf`. O membro é escrito somente em stdout; nenhum arquivo do archive é extraído no disco e nenhum código do pacote é executado.

Quando existe `.cargo_vcs_info.json`, o comando valida `git.sha1` e `path_in_vcs` contra os campos correspondentes de P225. Se o membro falta, verifica a listagem do archive e exige que P225 use uma base de pin diferente do metadata. Os commits das dez crates workspace e das três raízes são comparados aos commits nos SBOMs que as fornecem.

O comando usa o utilitário `tar` do host e não adiciona crates. No Windows desta execução, o `tar.exe` disponível era bsdtar; a geração foi feita em `rust:1.100.1-slim` com o cache montado somente para leitura.

## Artefatos

- [CSV por purl](sbom/A00-P231-CARGO-ARCHIVE-SOURCE-PINS-2026-12-13.csv) — 663 registros: 650 archives registry, dez componentes workspace e três raízes.
- [Resumo com hashes dos insumos e da saída](sbom/A00-P231-CARGO-ARCHIVE-SOURCE-PINS-SUMMARY-2026-12-13.json).
- [Implementação Rust](../../tools/mesh-architecture/src/dependency_atlas/source_pins.rs) e [despacho da CLI](../../tools/mesh-architecture/src/main.rs).

Comando, da raiz do repositório (substitua `CARGO_ARCHIVE_DIR` pelo diretório de cache Cargo que contém os `.crate`):

```text
cargo run --locked --manifest-path tools/mesh-architecture/Cargo.toml -- atlas cargo-sourcepins docs/analysis/sbom 2026-12-13 CARGO_ARCHIVE_DIR \
  freenet-core@0.2.177=docs/analysis/sbom/A00-P217-FREENET-V0.2.177-LINUX-DEFAULT.cdx.json \
  fips-mesh@0.5.3=docs/analysis/sbom/A00-P218-FIPS-V0.5.3-LINUX-DEFAULT.cdx.json \
  libp2p@0.57.1-no-default-noise-quic=docs/analysis/sbom/A00-P218-RUST-LIBP2P-V0.57.1-LINUX-NO-DEFAULT-NOISE-QUIC.cdx.json \
  docs/analysis/sbom/A00-P219-REGISTRY-ARCHIVE-CHECKSUMS-2026-12-13.csv \
  docs/analysis/sbom/A00-P225-UPSTREAM-DEPENDENCY-NODES-2026-12-13.csv
```

## Resultado

- 650/650 archives foram encontrados e seus hashes observados coincidiram com P219 e P225.
- 643 archives continham `.cargo_vcs_info.json`; `git.sha1` e `path_in_vcs` coincidiram com os campos P225 em 643/643.
- Sete archives não continham esse membro. P225 mantém suas bases separadas de tag, histórico ou reconciliação de conteúdo em P223/P225.
- O caso `symlink@0.1.0` preserva dois commits candidatos compatíveis com os arquivos do pacote; o comando não reduz essa ambiguidade a um pin único.
- Os dez registros workspace e três candidate roots tiveram `source_commit` conferido com o SBOM de origem.
- Os 663 registros P225 foram comparados por purl: nenhum commit, path, base ou status divergiu do atlas de referência.

## Verificações e limites

- `cargo fmt --manifest-path tools/mesh-architecture/Cargo.toml -- --check` — passou.
- `cargo run --locked ... atlas cargo-sourcepins ...` em `rust:1.100.1-slim` — compilou, leu os 650 archives e gerou CSV e JSON.
- Importação independente do CSV e comparação com P225 — 663 registros, zero divergências; SHA-256 da saída coincide com o resumo.
- `cargo test` — não executado.

O resultado verifica que os hashes identificam os mesmos archives examinados e que, em 643 deles, os pins declarados no metadata foram extraídos corretamente. Ele não confirma que esses 643 commits existem no repositório upstream correspondente ou que representam os bytes usados na publicação, nem autentica o publicador. Os sete pins sem metadata são sustentados pelas reconciliações separadas de tags/histórico/conteúdo. A normalização das 335 raízes de repositório e a verificação upstream em escala continuam pendentes. Nenhum candidato foi executado; nenhuma dependência, nota, seleção, arquitetura ou snapshot mudou; Gate A00 permanece PENDENTE.
