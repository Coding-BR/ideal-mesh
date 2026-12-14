# A00 P345 — comparação dos build scripts serde com o pin upstream

Data: 14/12/2026. **Consulta read-only do source upstream pinado e comparação de dois arquivos; nenhum código, script de build, candidato ou teste foi executado.**

## Objetivo, escopo, risco e aceite

- **Objetivo:** recuperar evidência upstream para os dois build scripts de `serde`/`serde_core` que P233 não comparou, sem repetir `cargo package`.
- **Escopo:** apenas `serde@1.0.229/build.rs` e `serde_core@1.0.229/build.rs`, nos archives do perfil FIPS P218 e no commit registrado por P231.
- **Risco:** transformar a comparação de um arquivo em prova de identidade do crate completo ou ignorar que a seleção de uma versão yanked impediu a comparação P233.
- **Aceite:** confirmar pin e path VCS pelo metadata do archive, verificar checksum do archive P219 e comparar os dois arquivos contra o mesmo commit/path upstream. Os dois arquivos passaram; o crate completo permanece sem comparação.

## Método e resultado

P231 registra para ambos os archives o commit `7fc3b4c30c94f73a96ebd1553f2b090d928fc3a8`, metadata VCS coincidente e caminhos `serde` e `serde_core`. Os SHA-256 dos archives também coincidem com P219: `serde` `4148590afebada386688f18773da617792bf2ef03ffc1e4cbd2b1d45b023e0ba`; `serde_core` `67dca2c9c51e58a4791a4b1ed58308b39c64224d349a935ab5039aa360942a48`.

Os arquivos foram lidos dos archives locais com `tar -xOf` e obtidos do commit upstream fixado. O conteúdo normalizado para LF coincidiu integralmente:

| Archive | Source no commit pinado | Caracteres normalizados | Resultado |
| --- | --- | ---: | --- |
| `serde@1.0.229` | [`serde/build.rs`](https://github.com/serde-rs/serde/blob/7fc3b4c30c94f73a96ebd1553f2b090d928fc3a8/serde/build.rs) | 2.471 | idêntico |
| `serde_core@1.0.229` | [`serde_core/build.rs`](https://github.com/serde-rs/serde/blob/7fc3b4c30c94f73a96ebd1553f2b090d928fc3a8/serde_core/build.rs) | 4.252 | idêntico |

## Limites e consequência para P35

P233 continua `cargo-package-failed` para os dois crates porque as dependências exatas yanked impedem `cargo package`. Esta comparação fecha a proveniência do arquivo `build.rs` de cada archive para o commit/path já pinado, mas não compara os demais membros dos crates e não altera o resultado agregado P233. Os dois scripts consultam a versão de `rustc` e geram `private.rs` no `OUT_DIR`; P344 mantém a exigência de controlar e registrar wrappers/ferramentas no laboratório.

P35 segue **não aceito**. Nenhuma dependência, seleção, snapshot, ADR ou arquitetura mudou; nenhum build, teste, script, candidato ou tráfego de validação foi executado. Gate A00 permanece pendente.
