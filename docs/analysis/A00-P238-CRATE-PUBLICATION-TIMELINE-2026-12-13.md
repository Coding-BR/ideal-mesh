# A00 P238 — cronologia dos resíduos `foo` e `appveyor.yml`

Data: 13/12/2026. Estado: a cronologia explica a ausência de `appveyor.yml` do release de `symlink`; a ausência de `bs58/foo` continua sem causa demonstrada. Gate A00 permanece PENDENTE.

## Objetivo e método

Confrontar os dois membros source-only mantidos em aberto pelo [P237](A00-P237-CARGO-REGENERATED-MEMBERS-CLASSIFICATION-2026-12-13.md) com os horários exatos de criação dos releases e dos commits candidatos. As datas vieram dos endpoints públicos da API do crates.io e do GitLab; o commit de `bs58` e sua árvore foram conferidos no GitHub. Os `.crate` locais foram validados pelo SHA-256 e consultados como tar, sem executar código de candidato.

## `symlink@0.1.0`: `appveyor.yml` foi adicionado depois do release

O crates.io registra `created_at=2017-01-27T06:32:44.213617Z` para [symlink 0.1.0](https://crates.io/api/v1/crates/symlink/0.1.0). No GitLab, o commit `f9fef0c05d2594bcfa763810046a473403d1cb53`, que não contém `appveyor.yml`, foi criado às `2017-01-26T15:47:03-02:00` (`17:47:03Z`). O commit `06fb69dc5a091e85c53b57b8f9b56c88cdc346b8`, que adiciona o arquivo, foi criado às `2017-01-27T05:46:46-02:00` (`07:46:46Z`) ([API do commit](https://gitlab.com/api/v4/projects/chris-morgan%2Fsymlink/repository/commits/06fb69dc5a091e85c53b57b8f9b56c88cdc346b8)).

Assim, o release foi registrado **1 h 14 min 2 s antes** da criação do commit que adiciona `appveyor.yml`. Se os horários dos registros estiverem corretos, esse commit posterior não pode explicar a árvore publicada; a ausência do arquivo no `.crate` é compatível com a publicação anterior ao commit. O candidato `f9fef0c...` é cronologicamente plausível, mas não há tag ou pin VCS no archive para provar que foi o checkout efetivamente usado. A diferença bruta do P235 permanece no CSV: esta conclusão contextualiza o caminho, não altera os hashes nem promove o candidato a equivalente.

## `bs58@0.5.1`: cronologia compatível, ausência ainda aberta

O crates.io registra `created_at=2024-03-19T12:50:23.529199Z` para [bs58 0.5.1](https://crates.io/api/v1/crates/bs58/0.5.1). O commit `7d3c9282d2595612e5474df93dd0e017db9b684f`, que atualiza a versão para 0.5.1, foi criado às `2024-03-19T12:39:42Z`; sua árvore no GitHub inclui o arquivo [`foo`](https://github.com/Nullus157/bs58-rs/commit/7d3c9282d2595612e5474df93dd0e017db9b684f). O release foi registrado 10 min 41 s depois.

O `.crate` local tem SHA-256 `bf88ba1141d185c399bee5288d850d63b8369520c1eafc32a0430b5b6c287bf4`, igual ao checksum da API, e não contém `foo`. A sequência temporal é compatível com esse commit estar disponível quando o release foi publicado, mas não explica por que o arquivo vazio rastreado ficou fora do archive. O SHA VCS é apenas metadata de apoio; conforme a ressalva do [Cargo Book](https://doc.rust-lang.org/cargo/commands/cargo-package.html#cargo_vcs_infojson-format), não autentica a árvore do tarball. `foo` continua sem causa demonstrada.

Como controle, `cargo package --no-verify --list` no checkout desse commit terminou com código 0 e listou `foo`. Portanto, a seleção padrão do Cargo naquele checkout não explica a omissão do arquivo no `.crate` publicado. Uma primeira tentativa `--offline` não resolveu a dependência `base58` por falta do índice/pacote no cache; a listagem online completou. Nenhum build script, teste ou código do candidato foi executado. O resultado não revela se o diretório de publicação tinha uma árvore diferente.

## Resultado para a comparação P235

- A divergência de `symlink/appveyor.yml` é explicável pela ordem temporal: o commit que o adiciona é posterior ao registro do release. O candidato sem esse arquivo é plausível, não confirmado.
- A divergência de `bs58/foo` persiste apesar de o commit que o rastreia preceder o release. Não foi encontrada regra de manifest ou `.gitignore` que explique sua exclusão.
- Os CSVs P233/P235, contagens e hashes foram preservados; nenhum dos oito candidatos residuais foi promovido a equivalente.
- Nenhum código de dependência, build script ou teste foi executado. Nenhum snapshot, ADR, requisito ou dependência foi alterado. **Sem mudança de arquitetura**; Gate A00 permanece PENDENTE.

## Evidência e reprodução

- O follow-up [P239](A00-P239-BS58-EMPTY-FILE-PACKAGING-2026-12-13.md) correlaciona `bs58/foo` ao commit corretivo “Remove accidental file” e a uma limitação específica da seleção/checagem de VCS do Cargo 1.76. A hipótese explica fortemente o archive, embora o processo do publicador continue sem log direto.

- API do release [symlink 0.1.0](https://crates.io/api/v1/crates/symlink/0.1.0) e API do commit que adiciona AppVeyor [06fb69d](https://gitlab.com/api/v4/projects/chris-morgan%2Fsymlink/repository/commits/06fb69dc5a091e85c53b57b8f9b56c88cdc346b8).
- API do release [bs58 0.5.1](https://crates.io/api/v1/crates/bs58/0.5.1) e [commit/árvore no GitHub](https://github.com/Nullus157/bs58-rs/commit/7d3c9282d2595612e5474df93dd0e017db9b684f).
- SHA-256 dos dois `.crate` locais comparado aos campos `checksum` da API; listagem de membros via `tar -tf`. Para `bs58`, `cargo package --no-verify --list` no checkout pinado incluiu `foo`; a tentativa offline não resolveu `base58`, e a listagem online posterior terminou com sucesso. A leitura não extrai nem executa scripts ou código dos candidatos.
