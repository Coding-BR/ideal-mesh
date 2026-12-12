# A00 P157 — revalidação do gate de versão `fdev` no Windows

- **Data:** 12/12/2026
- **Alvo fixado:** `freenet/freenet-core` `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`.
- **Objetivo:** confirmar se a condição de versão do `fdev.exe` documentada em P152/P153 permanece no código e E2E da tag mais recente analisada.
- **Escopo:** comparação de blobs de `scripts/install.ps1` e `install-e2e.yml`, além da leitura dos call sites Windows. Sem download ou execução de artefatos.

## Resultado

O blob Git de `scripts/install.ps1` em `v0.2.177` é `c5f5448b199317e790ea94adc74ff404481a0289`, idêntico ao blob do commit anterior `b1676a8` e ao mirror `hugo-site/static/install.ps1` do site em `5832f4d`. P152 registrou que o endpoint Windows servido correspondia a esse mesmo mirror na consulta de 12/12. O blob do workflow `install-e2e.yml` também é idêntico entre `b1676a8` e `v0.2.177` (`ea3de6ab523c58516961828de6f0e468ce0f65cb`). Não houve alteração nesses caminhos que fechasse a lacuna observada.

O caminho de `freenet.exe` chama `Verify-AuthenticodeBinary` e depois `Verify-ExtractedVersion`, comparando a versão retornada por `--version` com a release solicitada. Para `fdev.exe`, o instalador chama `Verify-AuthenticodeBinary` e copia o arquivo sem chamar `Verify-ExtractedVersion`. A verificação Authenticode, quando a assinatura é válida, confere status, timestamp e publisher `CN=Freenet Project Inc`; a função retorna nesse ramo sem comparar o FileVersion/ProductVersion do PE. Seu parâmetro `Version` é usado no ramo de binário não assinado legado.

O E2E Windows da mesma tag executa `fdev.exe --version` e valida apenas que a saída contenha `Freenet Development Tool X.Y.Z`. Não compara esse semver com `EXPECTED_VER_BASE`. P153 já confirmou, por artefatos públicos, `fdev.exe` Authenticode válido nas releases `v0.2.176` e `v0.2.177`, com versões PE diferentes e hashes coerentes com seus manifestos.

### Conclusão limitada

A lacuna Windows de P152/P153 permanece na fonte `v0.2.177`: Authenticode válido autentica o publisher do executável, mas não vincula a versão PE de `fdev.exe` à versão pedida para a release. Com manifesto validado, um pacote legitimamente assinado que contenha por engano um `fdev.exe` de versão distinta ainda não seria rejeitado por essa checagem. No fallback do bootstrap sem OpenSSL, a hipótese de replay de asset antigo segue condicionada a alteração conjunta do asset/manifesto e à ausência de assinatura Ed25519 verificada, como descrito em P152/P153.

Esta revalidação não baixou ou reexaminou os bytes do asset v0.2.177. P153 havia inspecionado os artefatos publicados de duas versões e confirmou que um binário antigo assinado existe publicamente; canal adulterado ou replay em instalação não foram observados. A conclusão não amplia a hipótese para ataque em trânsito genérico nem indica falha de Authenticode.

## Recomendação

Se o contrato de release exige que `fdev.exe` acompanhe a versão de `freenet.exe`, aplicar `Verify-ExtractedVersion` também a `fdev.exe` e comparar a saída do E2E com `EXPECTED_VER_BASE`. Se versões diferentes forem permitidas, declarar uma política compatível com faixa/versão mínima e testar esse limite explicitamente.

## Referências upstream

- [`Verify-AuthenticodeBinary` e retorno após validar assinatura](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/scripts/install.ps1#L214-L258).
- [Versão de `freenet.exe` verificada e fluxo de extração/cópia de `fdev.exe`](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/scripts/install.ps1#L451-L474).
- [E2E Windows: checagem do semver de `fdev.exe`](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/.github/workflows/install-e2e.yml#L929-L946).
- [P152 — instalador Windows ao vivo](A00-P152-FREENET-WINDOWS-INSTALLER-DEPLOYMENT-REVIEW-2026-12-12.md); [P153 — artefatos `fdev.exe`](A00-P153-FREENET-FDEV-SIGNED-ARTIFACT-REPLAY-REVIEW-2026-12-12.md); [P156 — instalador shell e E2E macOS](A00-P156-FREENET-FDEV-UNIX-INSTALLER-VERSION-VALIDATION-REVIEW-2026-12-12.md).

## Limites e verificação

- **Interfaces/arquitetura Ideal Mesh:** nenhuma alteração; sem mudança de ADR ou snapshot.
- **Verificação executada:** consultas read-only à API GitHub para SHA/tag/blob e leitura estática das fontes v0.2.177.
- **Não executado:** instalador, `fdev.exe`, workflow, teste, build, download ou instalação.
- **Estado A00:** pendente; esta revalidação não aprova a adoção do Freenet.
