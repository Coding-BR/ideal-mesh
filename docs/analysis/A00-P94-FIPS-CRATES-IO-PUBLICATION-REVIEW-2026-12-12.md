# A00 P94 — publicação crates.io e vínculo do artefato FIPS

Data: 12/12/2026

Estado: leitura estática do workflow, script de empacotamento, `Cargo.toml` e notas do FIPS `v0.5.3`, commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`, mais consulta pontual ao endpoint público do crates.io em 12/12/2026. Nenhum workflow, build, teste ou publicação foi executado. Configurações reais do GitHub não foram consultadas.

## Conclusão

O workflow separa checagem e publicação: o job `check` roda em pushes para `maint`, tags `v*` e despacho manual; o job `publish` depende do sucesso da checagem e só passa a condição em push de tag estável `v*`, sem hífen. Um despacho manual, inclusive iniciado numa tag estável, não publica. O job de publicação limita o token ao ambiente `crates-io`; comentários no YAML dizem que o ambiente exige aprovação de mantenedor, mas a configuração efetiva do ambiente e do segredo não foi examinada.

O job `check` gera e envia um `.crate` como artefato. O job `publish`, porém, não baixa esse artefato: faz outro checkout e roda `cargo publish --locked -p fips-mesh`. O workflow não compara o hash do pacote checado com o conteúdo enviado ao registry, nem declara atestação de proveniência nessa etapa. Assim, o YAML não demonstra identidade byte a byte entre o artefato verificado e a publicação. Isso não demonstra que tenha ocorrido divergência; é uma lacuna de vínculo e proveniência.

O script cobre verificações úteis antes da publicação: nome e versão em relação à tag, limites e formato de keywords/categorias, `cargo publish --dry-run --locked`, empacotamento e build a partir do crate extraído, limite de tamanho e `cargo test --lib` no pacote extraído. Ele próprio delimita o que não cobre: token, propriedade do nome, rejeições específicas do upload e arquivos excluídos que não sejam lidos pelo build ou pelos testes. O pacote seleciona explicitamente fonte e arquivos de suporte; notas de release esclarecem que `cargo install fips-mesh` instala os binários, mas não configura o daemon como os pacotes de plataforma.

Classificação: gate de publicação com validações de conteúdo e metadados, mas com vínculo incompleto entre o arquivo checado e os bytes publicados. Lacuna estática de cadeia de suprimento; nenhuma vulnerabilidade ou divergência concreta foi confirmada.

Uma consulta ao registry encontrou `fips-mesh 0.5.3` publicado em 16/10/2026 e não marcado como yanked. O endpoint informa SHA-256 `979b7a14266ce32a783e3c1e78ff796b7a6efc165cbacc7ed47d1d95610cab51`; o archive servido pelo endpoint de download tinha 2.321.718 bytes e produziu o mesmo SHA-256. Isso confirma consistência entre a resposta de metadados e os bytes que o registry serviu nesta consulta. Como ambos vêm do mesmo registry, não é uma atestação independente e não prova que sejam os bytes criados/testados pelo job de CI.

## Evidência observada

- `.github/workflows/crate.yml` dispara em `maint`, tags `v*` e `workflow_dispatch`; o job de checagem envia `target/crate-check/*.crate` como artefato.
- O job `publish` tem `needs: check` e condição que exige evento `push`, ref de tag `v*` e ausência de `-` no nome. Usa o ambiente `crates-io` e expõe `CARGO_REGISTRY_TOKEN` somente ao passo `cargo publish --locked -p fips-mesh`.
- Não há passo `download-artifact` nem comparação de digest no job `publish`; ele recompõe a publicação a partir do checkout.
- `testing/check-crate.sh` verifica versão da tag, regras de keywords e categorias (consultando slugs do crates.io), executa dry run bloqueado pelo lockfile, limita o `.crate` a 10 MiB e roda testes da biblioteca após desempacotar o pacote. Falha de pré-condição ou consulta externa retorna erro, não sucesso silencioso.
- As limitações estão documentadas no próprio script: decisões dependentes do upload real e arquivos fora de `include` não lidos por build/testes não são cobertos.
- `Cargo.toml` inclui `/src/**`, `/build.rs`, `/benches/**`, README, licença, changelog e `/packaging/**`; o harness e o restante de `docs/` ficam fora do pacote.
- As notas `v0.5.3` descrevem o crate como opção para embutir a biblioteca e alertam que `cargo install` não instala serviços, configuração, grupo ou setup DNS necessários ao daemon.
- Consulta pontual ao API do crates.io confirmou versão `0.5.3`, licença MIT, estado `yanked = false`, data de publicação e checksum; o hash do archive baixado em memória coincidiu com o valor da API.

## Recomendações para o Ideal Mesh

- Vincular a publicação ao mesmo commit e digest do `.crate` efetivamente testado. Registrar o digest no recibo de CI e compará-lo ao arquivo disponível no registry após o upload; se a publicação recompõe o pacote, deixar essa etapa de recomposição explícita e verificável.
- Confirmar em configuração externa que o ambiente de publicação exige aprovação, proteger tags de release contra movimentação e restringir o token ao menor escopo necessário. O YAML sozinho não comprova essas regras.
- Ao adotar uma biblioteca publicada, validar o artefato distribuído e sua proveniência; não tratar `cargo install` como substituto da instalação operacional do daemon.

## Limites

- Apenas os arquivos versionados no commit fixado e os endpoints públicos da versão `0.5.3` foram consultados. Não foram examinados workflows/logs, regras de proteção, configuração do ambiente, escopo efetivo do token ou propriedade do crate. A coincidência do checksum do registry com o archive servido não o compara ao artefato da CI.
- Não foram executados `testing/check-crate.sh`, Cargo, build, testes, upload ou publicação.
- Sem nota de adoção ou mudança de arquitetura/dependências. Gate A00 continua PENDENTE.

## Referências fixadas

- FIPS `v0.5.3`, commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`: [triggers e job de checagem](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/crate.yml#L10-L50); [condição, ambiente e comando de publicação](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/.github/workflows/crate.yml#L52-L81); [limites declarados pelo script](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/testing/check-crate.sh#L7-L38); [checagens, empacotamento e teste do crate](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/testing/check-crate.sh#L82-L145); [nome, versão, metadados e lista de inclusão](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/Cargo.toml#L1-L34); [uso e limites de `cargo install`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/docs/releases/release-notes-v0.5.3.md#L130-L139); [crate para embedding](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/docs/releases/release-notes-v0.5.3.md#L232-L240).
- [Metadados públicos do `fips-mesh 0.5.3`](https://crates.io/api/v1/crates/fips-mesh/0.5.3); [archive servido pelo registry](https://crates.io/api/v1/crates/fips-mesh/0.5.3/download). SHA-256 comparado em memória em 12/12/2026.
- [P91 — confiança nos artefatos de release](A00-P91-FIPS-RELEASE-ARTIFACT-TRUST-REVIEW-2026-12-11.md); [P92 — fonte e publicação AUR](A00-P92-FIPS-AUR-SOURCE-AND-PUBLISH-REVIEW-2026-12-11.md); [P93 — fonte e validação do flake NixOS](A00-P93-FIPS-NIXOS-FLAKE-SOURCE-REVIEW-2026-12-12.md).
