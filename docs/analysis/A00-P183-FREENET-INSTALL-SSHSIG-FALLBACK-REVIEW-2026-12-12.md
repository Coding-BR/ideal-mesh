# A00 P183 — mitigação SSHSIG do fallback de assinatura no bootstrap Freenet

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** reavaliar o risco de bootstrap documentado em P149/P151 à luz do [PR #6826](https://github.com/freenet/freenet-core/pull/6826), que propõe verificar assinaturas do manifest com OpenSSH quando OpenSSL 3 não está disponível.

**Pin e estado:** na consulta de 12/12/2026, o PR permanecia aberto, sem merge, com base `997f6ee73db9f4f6cea026e386fed5121edfb69e` (main) e head `fd2eeca7b80ebc3a4c7196f77e1dafb485d88f1d`. A release mais recente era `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`; seus assets consultados incluem `.sig` e `.sigset`, mas não `.sshsig`. O `install.sh` no main não contém o fallback SSHSIG. Portanto, o PR ainda não muda o código de main nem a release publicada; o endpoint servido não foi consultado novamente nesta revisão.

**Escopo:** leitura estática do diff do PR em `scripts/install.sh`, `scripts/release-sshsig-sign.sh`, workflow de release, testes-fonte e documentação de publicação; comparação com o main e assets da release consultados pela API do GitHub. Nenhum script, teste, build, assinatura, instalação ou etapa de release foi executado.

**Aceite:** identificar em quais hosts a nova assinatura seria verificada, se um erro de assinatura ainda pode virar fallback, o que o workflow exige para releases novas e quais partes do registro P149/P151 permanecem abertas.

## Mudança proposta

Quando OpenSSL 3 existe, `install.sh` continua verificando a assinatura Ed25519 raw `.sig`; uma assinatura inválida é fatal e não cai para SSHSIG. Sem OpenSSL 3, `ssh-keygen -Y verify` usa o novo `SHA256SUMS.txt.sshsig`, com principal, namespace e chave pública Ed25519 fixos. A assinatura SSHSIG usa a mesma chave Ed25519 legacy da `.sig`: isso amplia a disponibilidade do verificador para hosts sem OpenSSL 3, mas não adota a `.sigset` híbrida Ed25519 + ML-DSA-87 que o updater Rust exige.

O novo signer converte a chave PKCS#8 em arquivo OpenSSH dentro de diretório temporário privado, compara a chave derivada à chave pública pinada, assina o manifest, verifica o resultado e desativa tracing. O workflow exige o asset `.sshsig` antes de anexá-lo ao draft e valida a assinatura servida pelo próprio verificador do instalador. Isso protege o caminho de novas releases caso o PR seja integrado e o pipeline conclua como esperado.

## Lacuna que permanece

O fluxo conserva explicitamente o fallback permissivo nos casos que P149 identificou:

- Se OpenSSL 3 não existir e `ssh-keygen -Y verify` não estiver disponível, o instalador avisa e retorna sucesso.
- Se o host tiver `ssh-keygen`, mas a release não fornecer `.sshsig`, o verificador também avisa e retorna sucesso. No fluxo principal, a falha ou ausência no download opcional apaga o arquivo local antes de chamar o verificador, chegando ao mesmo caso.
- Os testes-fonte novos afirmam sucesso (`0`) para `.sshsig` ausente e para ausência de qualquer verificador. Logo, a falha aberta é comportamento intencional do PR, não um caso apenas inferido desta leitura.
- Releases já publicadas, incluindo a `v0.2.177` consultada, não têm `.sshsig`; a alteração de workflow proposta não acrescenta retroativamente esse asset.

Assim, o PR reduz o caminho comum sem assinatura em hosts com OpenSSH compatível **quando** a release contém a nova assinatura, mas não fecha o downgrade em instalações antigas, em releases sem o asset, quando seu download falha, ou em hosts sem backend. O checksum continua demonstrando consistência com o manifest baixado, sem autenticar a origem do próprio manifest. Como em P149/P151, nenhuma exploração ou comprometimento foi observado; substituir o manifest e os arquivos exige controle da origem/canal ou outra quebra da fronteira de distribuição.

## Escopo e estado da distribuição

O PR altera o instalador shell `scripts/install.sh`; não altera `scripts/install.ps1` nem o source mirror `freenet/web`. P151 é uma observação histórica do arquivo servido em 12/12/2026, não prova do conteúdo atual após qualquer deployment posterior. Para encerrar essa fronteira, será necessário confirmar integração, nova release com `.sshsig`, atualização coordenada do mirror e comparação do conteúdo servido em `freenet.org`.

O PR informa testes para assinaturas válidas, manifest alterado, chave errada, namespace incorreto, arquivo vazio, paridade de chave e wiring do workflow. O teste-fonte também preserva explicitamente os dois caminhos permissivos descritos acima. Nada foi executado nesta revisão; na consulta, a API do GitHub listava 21 check-runs e o job `Windows Service Unit` ainda estava em andamento. Isso não é evidência de suíte completa ou de deployment.

## Resultado para o Gate A00

**Mitigação parcial; lacuna de fail-open permanece.** Na consulta original, OpenSSH poderia verificar assinaturas em hosts sem OpenSSL 3 para releases novas que publicassem `.sshsig`; a segurança continua baseada na mesma chave Ed25519. A ausência de assinatura ou backend ainda resulta em instalação permitida após aviso. A release `v0.2.177` e o main `997f6ee` usados naquele momento ainda não incluíam a mudança; a rechecagem P185 abaixo atualiza o estado do main.

Manter P149 em aberto até que o caminho padrão falhe fechado quando não puder autenticar o manifest, ou até que uma exceção de compatibilidade seja explícita e aprovada. Antes de recomendar o instalador, revisar separadamente o `.ps1` e verificar mirror/deployment público. Sem CVSS, adoção, alteração de dependência ou mudança arquitetural; matriz N/D e Gate A00 PENDENTE.

## Fontes fixadas

- [PR #6826 e estado aberto](https://github.com/freenet/freenet-core/pull/6826)
- [`install.sh` no head do PR — seleção de verificador e fallback](https://github.com/freenet/freenet-core/blob/fd2eeca7b80ebc3a4c7196f77e1dafb485d88f1d/scripts/install.sh#L460-L521) · [download opcional de `.sshsig`](https://github.com/freenet/freenet-core/blob/fd2eeca7b80ebc3a4c7196f77e1dafb485d88f1d/scripts/install.sh#L1400-L1412)
- [Signer SSHSIG no head do PR](https://github.com/freenet/freenet-core/blob/fd2eeca7b80ebc3a4c7196f77e1dafb485d88f1d/scripts/release-sshsig-sign.sh#L1-L122)
- [Workflow de assinatura e verificação do draft](https://github.com/freenet/freenet-core/blob/fd2eeca7b80ebc3a4c7196f77e1dafb485d88f1d/.github/workflows/cross-compile.yml#L921-L946) · [upload e verificação do asset servido](https://github.com/freenet/freenet-core/blob/fd2eeca7b80ebc3a4c7196f77e1dafb485d88f1d/.github/workflows/cross-compile.yml#L1051-L1092)
- [Testes-fonte dos casos ausentes e sem verificador](https://github.com/freenet/freenet-core/blob/fd2eeca7b80ebc3a4c7196f77e1dafb485d88f1d/scripts/test-install-sh.sh#L740-L808)
- [Main usado na consulta original, sem SSHSIG no instalador](https://github.com/freenet/freenet-core/blob/997f6ee73db9f4f6cea026e386fed5121edfb69e/scripts/install.sh) · [release `v0.2.177`](https://github.com/freenet/freenet-core/releases/tag/v0.2.177)
- [P149 — política de assinatura do bootstrap](A00-P149-FREENET-BOOTSTRAP-INSTALLER-SIGNATURE-DOWNGRADE-REVIEW-2026-12-12.md) · [P151 — instalador observado ao vivo](A00-P151-FREENET-LIVE-INSTALLER-DEPLOYMENT-VERIFY-2026-12-12.md)

## Rechecagem de estado — 12/12/2026 (P185)

O main avançou para `c5f6a27ac3edb3d37284f4fe73795a2d46043dfc` e agora contém o primeiro conjunto da #6826: `install.sh` tenta OpenSSH se OpenSSL 3 não existir, e o workflow gera/associa o asset SSHSIG. A PR permanece aberta com head `fd2eeca`; seu segundo commit acrescenta asserções do asset servido e do Gate B. A release mais recente continua `v0.2.177`, anterior ao commit e sem `.sshsig`. O código do main mantém o caminho permissivo: sem verificador ou sem `.sshsig`, avisa e retorna sucesso, seguindo apenas com checksum. Assim, substitui-se a conclusão histórica “main não contém a mudança” por “primeiro conjunto integrado; autenticação ainda não garantida em todos os hosts/releases”. P149 permanece aberto. [Main `install.sh`](https://github.com/freenet/freenet-core/blob/c5f6a27ac3edb3d37284f4fe73795a2d46043dfc/scripts/install.sh#L425-L480) · [PR #6826](https://github.com/freenet/freenet-core/pull/6826) · [release `v0.2.177`](https://github.com/freenet/freenet-core/releases/tag/v0.2.177).

## Rechecagem de estado — 12/12/2026 (P187)

A API do GitHub agora marca #6826 como fechada/merged em `2026-12-13T00:03:17Z` (21:03 de 12/12 em São Paulo), com merge commit `c5f6a27ac3edb3d37284f4fe73795a2d46043dfc`; o `main` aponta para esse SHA. Isso substitui o estado aberto registrado por P185. A versão integrada mantém a validação SSHSIG e o workflow de assinatura/Gate B, mas no caminho sem OpenSSL 3 também preserva explicitamente retorno de sucesso quando não há verificador ou a release não publica `.sshsig`.

A API de releases continua apontando `v0.2.177` como a mais recente, publicada antes do merge e sem `SHA256SUMS.txt.sshsig`. O `install.sh` do repositório `freenet/web` em `main` `c2427b9f8345c21161194e37a875080c9a4d38ff` não contém SSHSIG; a resposta HTTPS atual de `freenet.org/install.sh` retorna HTTP 200 e coincide com esse arquivo após normalizar quebras de linha (SHA-256 `f2f0f77e4f2dbafd3a752e21056255a34411d5341e53d05cfeaf248256b9ab72`). Portanto, o bootstrap shell servido não recebeu a mudança do core. O endpoint Windows não foi rechecado nesta atualização.

Resultado: integração no core concluída, correção do caminho de instalação/distribuição ainda incompleta. P149 permanece aberto: o main exige falha para assinatura presente inválida, mas permite continuar com checksum sem autenticidade se o host não tem backend ou se o asset ainda não existe; release publicada e script servido ainda estão sem SSHSIG. Nenhum teste, build, instalação ou script foi executado aqui. [PR #6826](https://github.com/freenet/freenet-core/pull/6826) · [main `install.sh`](https://github.com/freenet/freenet-core/blob/c5f6a27ac3edb3d37284f4fe73795a2d46043dfc/scripts/install.sh#L460-L521) · [release `v0.2.177`](https://github.com/freenet/freenet-core/releases/tag/v0.2.177) · [espelho web no commit observado](https://github.com/freenet/web/blob/c2427b9f8345c21161194e37a875080c9a4d38ff/hugo-site/static/install.sh) · [instalador servido](https://freenet.org/install.sh) · [P187](A00-P187-FREENET-SSHSIG-MERGE-LIVE-DEPLOYMENT-RECHECK-2026-12-12.md).
