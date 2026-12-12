# A00 P94 — publicação crates.io e vínculo do artefato FIPS

Data: 12/12/2026

Estado: leitura estática do workflow, script de empacotamento, `Cargo.toml` e notas do FIPS `v0.5.3`, commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`, mais consulta ao registry e aos metadados do run público de release em 12/12/2026. Nenhum workflow, build, teste ou publicação foi acionado por esta revisão. Configurações reais do GitHub não foram consultadas.

## Conclusão

O workflow separa checagem e publicação: o job `check` roda em pushes para `maint`, tags `v*` e despacho manual; o job `publish` depende do sucesso da checagem e só passa a condição em push de tag estável `v*`, sem hífen. Um despacho manual, inclusive iniciado numa tag estável, não publica. O job de publicação limita o token ao ambiente `crates-io`; comentários no YAML dizem que o ambiente exige aprovação de mantenedor, mas a configuração efetiva do ambiente e do segredo não foi examinada.

O job `check` gera e envia um `.crate` como artefato. O job `publish`, porém, não baixa esse artefato: faz outro checkout e roda `cargo publish --locked -p fips-mesh`. O YAML não compara o hash do pacote checado com o conteúdo enviado ao registry, nem declara atestação de proveniência nessa etapa. Para a release `v0.5.3`, consultei o run público no SHA auditado e comparei o `.crate` de seu artefato com o archive do crates.io: tamanho e SHA-256 coincidiram. Há evidência forte de identidade para essa release concreta, mas o workflow não impõe essa comparação para releases futuras.

O script cobre verificações úteis antes da publicação: nome e versão em relação à tag, limites e formato de keywords/categorias, `cargo publish --dry-run --locked`, empacotamento e build a partir do crate extraído, limite de tamanho e `cargo test --lib` no pacote extraído. Ele próprio delimita o que não cobre: token, propriedade do nome, rejeições específicas do upload e arquivos excluídos que não sejam lidos pelo build ou pelos testes. O pacote seleciona explicitamente fonte e arquivos de suporte; notas de release esclarecem que `cargo install fips-mesh` instala os binários, mas não configura o daemon como os pacotes de plataforma.

Classificação: o workflow não impõe um vínculo por digest, mas a execução pública da tag `v0.5.3` confirma que o artefato produzido no job de checagem coincide com o pacote servido pelo crates.io. Nenhuma divergência concreta ou vulnerabilidade foi confirmada; permanece a lacuna de garantia automatizada para releases futuras.

Uma consulta ao registry encontrou `fips-mesh 0.5.3` publicado em 16/10/2026 e não marcado como yanked. O endpoint informa SHA-256 `979b7a14266ce32a783e3c1e78ff796b7a6efc165cbacc7ed47d1d95610cab51`; o archive servido pelo endpoint de download tinha 2.321.718 bytes e produziu esse hash. O arquivo interno `fips-mesh-0.5.3.crate` baixado do artefato `crate` do run #4 de Actions também tinha 2.321.718 bytes e o mesmo SHA-256. A coincidência dos hashes sustenta a identidade entre o artefato do GitHub e o pacote do crates.io para a release observada; a resposta de checksum da API é corroborativa, não uma atestação independente.

## Evidência observada

- `.github/workflows/crate.yml` dispara em `maint`, tags `v*` e `workflow_dispatch`; o job de checagem envia `target/crate-check/*.crate` como artefato.
- O job `publish` tem `needs: check` e condição que exige evento `push`, ref de tag `v*` e ausência de `-` no nome. Usa o ambiente `crates-io` e expõe `CARGO_REGISTRY_TOKEN` somente ao passo `cargo publish --locked -p fips-mesh`.
- O run público #4 da tag `v0.5.3` (ID `38949069876`) terminou com sucesso no SHA `f4a5b4a8e61e340e6be7551608109a5c399f8353`, igual ao checkout auditado. Metadados mostram sucesso dos jobs `Check the crate` e `Publish to crates.io`, incluindo os passos de checagem, upload do artefato e publicação; logs detalhados não foram examinados.
- O artefato `crate` do run (ID `12068211020`, não expirado) contém `fips-mesh-0.5.3.crate` de 2.321.718 bytes. Seu SHA-256 é igual ao do archive baixado do crates.io e ao checksum da API: `979b7a14266ce32a783e3c1e78ff796b7a6efc165cbacc7ed47d1d95610cab51`.
- Não há passo `download-artifact` nem comparação de digest no YAML do job `publish`; ele recompõe a publicação a partir do checkout. A equivalência acima foi verificada externamente para `v0.5.3`, não é uma condição automática para a próxima release.
- `testing/check-crate.sh` verifica versão da tag, regras de keywords e categorias (consultando slugs do crates.io), executa dry run bloqueado pelo lockfile, limita o `.crate` a 10 MiB e roda testes da biblioteca após desempacotar o pacote. Falha de pré-condição ou consulta externa retorna erro, não sucesso silencioso.
- As limitações estão documentadas no próprio script: decisões dependentes do upload real e arquivos fora de `include` não lidos por build/testes não são cobertos.
- `Cargo.toml` inclui `/src/**`, `/build.rs`, `/benches/**`, README, licença, changelog e `/packaging/**`; o harness e o restante de `docs/` ficam fora do pacote.
- As notas `v0.5.3` descrevem o crate como opção para embutir a biblioteca e alertam que `cargo install` não instala serviços, configuração, grupo ou setup DNS necessários ao daemon.
- Consulta pontual ao API do crates.io confirmou versão `0.5.3`, licença MIT, estado `yanked = false`, data de publicação e checksum; o hash do archive baixado em memória coincidiu com o valor da API.

## Recomendações para o Ideal Mesh

- Automatizar para cada release a comparação entre o digest do `.crate` após o job de checagem e o pacote servido pelo registry, vinculando ambos ao mesmo commit; emitir proveniência assinada para que a verificação não dependa de uma conferência posterior.
- Confirmar em configuração externa que o ambiente de publicação exige aprovação, proteger tags de release contra movimentação e restringir o token ao menor escopo necessário. O YAML sozinho não comprova essas regras.
- Ao adotar uma biblioteca publicada, validar o artefato distribuído e sua proveniência; não tratar `cargo install` como substituto da instalação operacional do daemon.

## Limites

- Foram consultados os arquivos versionados no commit, metadados públicos do run e do artefato, e endpoints da versão `0.5.3`; os logs detalhados do workflow, regras de proteção, configuração do ambiente, escopo efetivo do token e propriedade do crate não foram examinados. A verificação de igualdade cobre somente a release `v0.5.3` observada.
- Não foram executados `testing/check-crate.sh`, Cargo, build, testes, upload ou publicação.
- Sem nota de adoção ou mudança de arquitetura/dependências. Gate A00 continua PENDENTE.

## Referências fixadas

- FIPS `v0.5.3`, commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`: [triggers e job de checagem](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/crate.yml#L10-L50); [condição, ambiente e comando de publicação](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/crate.yml#L52-L81); [limites declarados pelo script](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/testing/check-crate.sh#L7-L38); [checagens, empacotamento e teste do crate](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/testing/check-crate.sh#L82-L145); [nome, versão, metadados e lista de inclusão](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/Cargo.toml#L1-L34); [uso e limites de `cargo install`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/docs/releases/release-notes-v0.5.3.md#L130-L139); [crate para embedding](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/docs/releases/release-notes-v0.5.3.md#L232-L240).
- [Run público da tag `v0.5.3` e seus dois jobs](https://github.com/jmcorgan/fips/actions/runs/38949069876); [metadados públicos do artefato](https://api.github.com/repos/jmcorgan/fips/actions/artifacts/12068211020); [metadados públicos do `fips-mesh 0.5.3`](https://crates.io/api/v1/crates/fips-mesh/0.5.3); [archive servido pelo registry](https://crates.io/api/v1/crates/fips-mesh/0.5.3/download). Os arquivos `.crate` do artefato e do registry foram baixados em memória e comparados por tamanho e SHA-256 em 12/12/2026.
- [P91 — confiança nos artefatos de release](A00-P91-FIPS-RELEASE-ARTIFACT-TRUST-REVIEW-2026-12-11.md); [P92 — fonte e publicação AUR](A00-P92-FIPS-AUR-SOURCE-AND-PUBLISH-REVIEW-2026-12-11.md); [P93 — fonte e validação do flake NixOS](A00-P93-FIPS-NIXOS-FLAKE-SOURCE-REVIEW-2026-12-12.md).
