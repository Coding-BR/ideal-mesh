# A00 P217 — SBOM nativo Linux e geração reprodutível do Freenet

Data: 13/12/2026.

## Objetivo e fonte

Gerar um CycloneDX atual para o pacote Freenet `0.2.177`, fixado no commit `725d894a545d5c80abed12f53253413d800f336f`, e versionar o gerador para repetir a coleta. O clone upstream estava limpo. A coleta usou Rust/Cargo 1.100.1 em Linux x86-64; nenhum binário do Freenet foi compilado ou executado.

## Perfil e método

O perfil é `freenet@0.2.177`, defaults, alvo Linux x86-64. O grafo vem de `cargo tree --offline --locked --package freenet@0.2.177 --target x86_64-unknown-linux-gnu --edges normal,build`; dependências `dev` ficam excluídas. `cargo metadata --offline --locked` fornece o catálogo de pacotes, manifests e licenças. O gerador Rust em `tools/mesh-architecture/src/sbom.rs` associa os resultados, falha em identidades ambíguas ou pacotes ausentes e emite referências purl estáveis.

Para repetir num clone upstream limpo com as dependências já em cache, a partir deste workspace:

```sh
cargo run --locked -p mesh-architecture -- sbom cargo /caminho/freenet-core/crates/core/Cargo.toml freenet@0.2.177 x86_64-unknown-linux-gnu --output docs/analysis/sbom/A00-P217-FREENET-V0.2.177-LINUX-DEFAULT.cdx.json
```

O Cargo é chamado com `--offline --locked`; o comando precisa de `git` no PATH. O gerador usa as dependências existentes `serde_json` e `sha2`, sem acrescentar crates.

O hash global de `Cargo.lock` é SHA-256 após normalizar CRLF para LF. No commit atual, o resultado é `c0c1f0e19edc09b955a95314d882f2082d4a520639834859bc3b1ab9c26dfd3a`; isso identifica os bytes do blob Git LF e não depende do checkout Windows. O BOM registra commit, alvo, host de build, perfil, método do grafo e política de hash. Não inclui timestamp aleatório, para permitir saída byte a byte determinística.

## Resultado

O artefato [`A00-P217-FREENET-V0.2.177-LINUX-DEFAULT.cdx.json`](sbom/A00-P217-FREENET-V0.2.177-LINUX-DEFAULT.cdx.json) contém:

- raiz `freenet@0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`;
- host e alvo `x86_64-unknown-linux-gnu`;
- 402 componentes externos mais a raiz, 1.169 arestas `normal,build` e 92 dependências diretas;
- SHA-256 do arquivo CycloneDX `36a11871226a8a1b446ddf0006036e7410bce81569c670726a23ffc04ce3ff5e`.

Uma segunda emissão independente do mesmo commit e perfil teve o mesmo SHA-256 byte a byte. O CycloneDX CLI 0.33.1 validou o documento contra CycloneDX JSON 1.6. As declarações de licença Cargo foram preservadas literalmente; não foram interpretadas como SPDX nem avaliadas juridicamente. Os checksums dos componentes vêm do `Cargo.lock`; os arquivos `.crate` não foram rebaixados para verificação nesta rodada.

## Correção de escopo em P25/P216

P25 e P216 executaram `cargo tree` num host Windows com `--target x86_64-unknown-linux-gnu`. Isso descreve uma compilação cruzada Windows→Linux: as dependências de build continuam destinadas ao host Windows. Portanto, os 406 nós, 1.172 arestas e 93 dependências diretas registrados em P25/P216 não são o perfil de um build executado nativamente em Linux. A comparação P216 continua válida para aquele host e alvo, mas sua descrição anterior como grafo Linux nativo era imprecisa.

O perfil Linux nativo de P217 não contém o build-dependency direto `winres@0.1.12` nem suas dependências transitivas `toml@0.5.11`; também não contém `windows-link@0.2.1`, dependência condicional de `chrono`. Essas três identidades explicam a diferença de contagem para o grafo coletado no host Windows. P217 registra o host no próprio BOM para evitar misturar os perfis novamente.

## Verificações e limites

- `cargo fmt --all -- --check` — passou.
- `cargo check --locked --workspace` em `rust:1.100.1-slim` Linux — passou; apenas a ferramenta local foi compilada.
- CycloneDX CLI 0.33.1 `validate --input-version v1_6 --fail-on-errors` — passou.
- Duas emissões idênticas — SHA-256 igual.
- Nenhum `cargo test`, build de candidato, benchmark, runtime ou análise jurídica foi executado.

O snapshot abrange só o pacote Freenet, defaults e este alvo/host. Outros candidatos, targets, features, artefatos publicados, arquivos/notices e a revisão completa de licenças permanecem pendentes. A00 continua PENDENTE; não há seleção, adoção ou mudança arquitetural.
