# A00 P156 — vínculo de versão do `fdev` no instalador Unix

- **Data:** 12/12/2026
- **Alvo fixado:** `freenet/freenet-core` `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`.
- **Objetivo:** verificar se o instalador shell e o E2E macOS vinculam a versão de `fdev` à release selecionada.
- **Escopo:** leitura estática do instalador, do teste E2E macOS e relação com o snapshot do deployment público em P151. Nenhum arquivo ou binário foi executado.

## Resultado

Na tag `v0.2.177`, `scripts/install.sh` tem blob Git `bdc988e7802e00f2f4cd9a907fc2916afad5f6bc`, igual ao blob do mirror `hugo-site/static/install.sh` no commit web `5832f4ddb4becf17e7d53c3237326e6d8f4b482d`. P151 registrou que, na consulta daquele dia, `https://freenet.org/install.sh` correspondia integralmente ao mirror após normalizar line endings. Essa ligação se refere à observação P151; o endpoint é móvel.

O helper `verify_extracted_version` executa `--version` e compara o semver extraído com a versão esperada. Apesar do comentário geral sobre evitar replay entre releases, o único call site pré-instalação é `verify_extracted_version "$tmp_dir/freenet" "$version"`. O fluxo baixa `fdev` do mesmo tag e alvo, confirma seu SHA-256 contra o manifesto e o extrai, mas não chama `fdev --version` antes de movê-lo à pasta de instalação.

No passo E2E M2, o workflow baixa e executa o instalador live. Depois, compara `freenet --version` com `EXPECTED_VER_BASE`, mas para `fdev --version` só exige saída que comece com `Freenet Development Tool` seguida de um semver. O passo anterior do E2E para o DMG macOS aplica a mesma validação de formato, sem comparar o semver de `fdev` à release esperada.

### Classificação limitada

Há uma **lacuna de validação de coerência de versão** entre `freenet` e `fdev` na instalação shell e no E2E macOS. O instalador confirma que o pacote `fdev` bate com o hash do manifesto; não confirma que o binário relata a mesma versão da release. O E2E confirma que `fdev` inicia e imprime algum semver; não confirma igualdade com `EXPECTED_VER_BASE`.

O E2E M2 também exige nos logs “Release manifest signature verified”, então aquela execução bem-sucedida espera que a assinatura Ed25519 do manifesto tenha sido validada. Isso autentica o manifesto conforme a chave embutida, mas a checagem E2E ainda não detecta um manifesto legitimamente assinado que inclua, por erro de empacotamento, um `fdev` de versão diferente. O fallback sem OpenSSL analisado em P149 é outro caminho: o instalador pode continuar sem autenticar o manifesto, mas o passo E2E falha ao não encontrar a mensagem de assinatura. Portanto, o E2E publicado não cobre com sucesso esse fallback.

Não foi observado `fdev` Unix/macOS de versão divergente, erro de empacotamento, adulteração ou downgrade. P153 confirmou artefatos Windows de duas versões com FileVersion diferentes, mas isso não comprova divergência em artefatos Unix/macOS. Esta revisão não baixou nem executou arquivos de release.

## Recomendação

Se a política espera que `fdev` corresponda à release de `freenet`, validar seu `--version` no instalador antes de substituir arquivos e comparar esse valor com `EXPECTED_VER_BASE` nos jobs E2E macOS e Windows. Se a divergência for intencional, documentar a política de compatibilidade e testar o intervalo aceito explicitamente.

## Referências upstream

- [`verify_extracted_version` e sua comparação semver](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/scripts/install.sh#L198-L214).
- [Download e checksum do `fdev`; extração e única chamada ao verificador](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/scripts/install.sh#L1344-L1387).
- [E2E macOS M2: instalador live, gate de assinatura e versões](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/.github/workflows/install-e2e.yml#L404-L466).
- [E2E do DMG: versão de `freenet` comparada; `fdev` só precisa ter semver](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/.github/workflows/install-e2e.yml#L231-L244).
- [P151 — vínculo do instalador observado ao mirror do site](A00-P151-FREENET-LIVE-INSTALLER-DEPLOYMENT-VERIFY-2026-12-12.md); [P149 — fallback de assinatura sem OpenSSL 3](A00-P149-FREENET-BOOTSTRAP-INSTALLER-SIGNATURE-DOWNGRADE-REVIEW-2026-12-12.md); [P153 — artefatos `fdev.exe`](A00-P153-FREENET-FDEV-SIGNED-ARTIFACT-REPLAY-REVIEW-2026-12-12.md).

## Limites e verificação

- **Interfaces/arquitetura Ideal Mesh:** nenhuma alteração; sem mudança de ADR ou snapshot.
- **Verificação executada:** consulta read-only à API GitHub para comparar blob e ler fontes fixadas; leitura dos relatórios P149/P151/P153.
- **Não executado:** workflow, teste-fonte, script de instalação, `fdev`, download de artefatos de release ou instalação.
- **Estado A00:** pendente; o achado não determina que exista artefato divergente nem aprova a adoção do Freenet.
