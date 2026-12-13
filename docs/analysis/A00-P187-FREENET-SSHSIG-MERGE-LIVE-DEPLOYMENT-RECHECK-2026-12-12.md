# A00 P187 — integração SSHSIG e estado do instalador servido

Data: 12/12/2026 (America/Sao_Paulo).

## Objetivo e escopo

Atualizar P149/P183 após mudança no estado do PR Freenet #6826, conferir o instalador core no commit integrado, a release mais recente, o source mirror público e o script servido em `freenet.org`.

**Evidência consultada:** GitHub API para PR, `main`, release e conteúdo de arquivos; resposta HTTPS do endpoint público. Não executei instalador, shell script, teste ou build.

## Integração no core

A API do GitHub marca a PR #6826 como fechada e integrada em `2026-12-13T00:03:17Z` (21:03 de 12/12 em São Paulo). O merge commit é `c5f6a27ac3edb3d37284f4fe73795a2d46043dfc`, que também é o `main` consultado. A PR tinha head `fd2eeca7b80ebc3a4c7196f77e1dafb485d88f1d`. Isso atualiza o estado observado por P185, quando a PR ainda aparecia aberta.

No instalador core integrado, `find_openssl_v3` reconhece `openssl3` além de OpenSSL nos caminhos usuais. Se OpenSSL 3 estiver disponível, o manifest continua validado pela assinatura raw `.sig`. Sem OpenSSL 3, o script tenta `ssh-keygen -Y verify` para `.sshsig`, com chave, namespace e principal fixados. Uma assinatura SSHSIG presente que falha na verificação é fatal.

A lacuna do P149 foi reduzida, mas não fechada: o helper retorna sucesso com aviso quando não existe `.sshsig`; se não houver OpenSSL 3 nem `ssh-keygen -Y verify`, o dispatcher também avisa e retorna sucesso. O checksum verifica a consistência entre os arquivos e o manifest, sem autenticar a origem desse manifest. O workflow integrado adiciona a assinatura SSHSIG ao fluxo de novas releases e inclui verificação do asset servido e Gate B. Isso não retroage a releases existentes.

## Release atual

A API ainda identifica `v0.2.177` como release mais recente, publicada em `2026-12-12T17:45:49Z`, antes do merge. A lista de assets contém `SHA256SUMS.txt.sig` e `.sigset`, mas não `SHA256SUMS.txt.sshsig`. Portanto, mesmo com a nova versão do instalador core, um host sem OpenSSL 3 não consegue autenticar a release atual por SSHSIG e cai no caminho permissivo já documentado.

## Espelho e endpoint ao vivo

O `main` de `freenet/web` consultado aponta para `c2427b9f8345c21161194e37a875080c9a4d38ff`; seu `hugo-site/static/install.sh` tem blob Git `bdc988e7802e00f2f4cd9a907fc2916afad5f6bc` e não contém `sshsig` nem `ssh-keygen -Y verify`.

`https://freenet.org/install.sh` respondeu HTTP 200. Após normalizar CRLF/LF, o texto servido coincide byte a byte com o arquivo do espelho (`SHA-256` normalizado `f2f0f77e4f2dbafd3a752e21056255a34411d5341e53d05cfeaf248256b9ab72`). O endpoint ativo, portanto, continua sem a verificação SSHSIG do core. A cópia `install.ps1` não foi reconsultada; a análise anterior P152 permanece como registro histórico, sem atualização de deployment nesta revisão.

## Resultado para o Gate A00

O merge conclui a implementação no repositório core e prepara o workflow para produzir/validar `.sshsig` em novas releases. Ele não fecha o achado de bootstrap: a release corrente ainda não tem o asset e o script shell efetivamente servido ainda não contém a implementação. No caminho sem OpenSSL 3, o comportamento permissivo para ausência de autenticador/assinatura também continua explícito no core. P149 permanece aberto; sem CVSS, adoção ou nota, matriz N/D e Gate A00 PENDENTE. Sem mudança de arquitetura no Ideal Mesh; ADRs e snapshots inalterados.

## Fontes fixadas

- [PR #6826 e estado merged](https://github.com/freenet/freenet-core/pull/6826)
- [Commit integrado e `scripts/install.sh`](https://github.com/freenet/freenet-core/blob/c5f6a27ac3edb3d37284f4fe73795a2d46043dfc/scripts/install.sh)
- [Workflow integrado de release](https://github.com/freenet/freenet-core/blob/c5f6a27ac3edb3d37284f4fe73795a2d46043dfc/.github/workflows/cross-compile.yml)
- [Release atual `v0.2.177`](https://github.com/freenet/freenet-core/releases/tag/v0.2.177)
- [Source mirror `freenet/web` no commit `c2427b9`](https://github.com/freenet/web/blob/c2427b9f8345c21161194e37a875080c9a4d38ff/hugo-site/static/install.sh)
- [Endpoint vivo consultado](https://freenet.org/install.sh)
- [P149 — downgrade no bootstrap](A00-P149-FREENET-BOOTSTRAP-INSTALLER-SIGNATURE-DOWNGRADE-REVIEW-2026-12-12.md) · [P183 — análise do PR](A00-P183-FREENET-INSTALL-SSHSIG-FALLBACK-REVIEW-2026-12-12.md)
