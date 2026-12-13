# A00 P210 — rechecagem do rollout da assinatura no bootstrap Freenet

Data: 13/12/2026.

## Objetivo, escopo e método

Revalidar o achado P149/P151 após mudanças recentes no instalador inicial Freenet: confirmar o estado do `main` do core, a cópia no repositório web e o arquivo servido por `freenet.org/install.sh`.

O `main` de `freenet/freenet-core` foi consultado pelo Git no SHA `50ebd687ca3ef9cf9075032af3328b58d05c49bf`, commit de 13/12/2026 `fix: warn loudly when install.sh cannot verify the release signature (#6829)`. O `main` de `freenet/web` consultado foi `c2427b9f8345c21161194e37a875080c9a4d38ff`, de 12/12/2026. Um GET somente leitura ao endpoint público retornou HTTP 200; o corpo foi guardado temporariamente para comparação por Git blob. Não executei o instalador, os testes ou qualquer script upstream.

## Evidências

| Camada | Evidência | Conclusão e limite |
|---|---|---|
| Release disponível | A API pública do GitHub indicou `v0.2.177` como release mais recente observado; seu conjunto de assets inclui `SHA256SUMS.txt.sig`, sem `SHA256SUMS.txt.sshsig`. [Release `v0.2.177`](https://github.com/freenet/freenet-core/releases/tag/v0.2.177) · [Assets publicados](https://github.com/freenet/freenet-core/releases/expanded_assets/v0.2.177) | O asset OpenSSH do novo fluxo não está disponível nessa release. |
| Core `main` | O commit `50ebd68` adiciona verificação Ed25519 por `ssh-keygen -Y verify` quando há `.sshsig`. Assinatura presente inválida é fatal; quando não há `.sshsig`, `warn_unverified` termina em `return 0`. [Verificação SSHSIG](https://github.com/freenet/freenet-core/blob/50ebd687ca3ef9cf9075032af3328b58d05c49bf/scripts/install.sh#L462-L484) · [Fallback de aviso](https://github.com/freenet/freenet-core/blob/50ebd687ca3ef9cf9075032af3328b58d05c49bf/scripts/install.sh#L491-L543) | O commit melhora diagnóstico e acrescenta um verificador alternativo, mas ainda permite seguir sem autenticar o manifest se não houver verificador ou assinatura utilizável. |
| Chamador e publicação no core | `install.sh` tenta baixar `.sig` e `.sshsig`; falha de download é tratada como assinatura ausente e entregue ao fluxo que avisa e continua. [Downloads e chamada do verificador](https://github.com/freenet/freenet-core/blob/50ebd687ca3ef9cf9075032af3328b58d05c49bf/scripts/install.sh#L1422-L1438) | O caminho para versões sem `.sshsig` também permanece warn-only. |
| Testes-fonte do core | O arquivo de teste afirma que ausência de `.sshsig` ou de qualquer verificador deve avisar e retornar `0`. [Caso sem `.sshsig`](https://github.com/freenet/freenet-core/blob/50ebd687ca3ef9cf9075032af3328b58d05c49bf/scripts/test-install-sh.sh#L750-L763) · [Caso sem verificador](https://github.com/freenet/freenet-core/blob/50ebd687ca3ef9cf9075032af3328b58d05c49bf/scripts/test-install-sh.sh#L818-L824) | Comportamento confirmado pela leitura da expectativa no fonte; nenhum teste foi executado. |
| Mirror web | No `main` de `freenet/web`, o blob de `hugo-site/static/install.sh` é `bdc988e7802e00f2f4cd9a907fc2916afad5f6bc`, igual ao instalador vivo. [Mirror fixado](https://github.com/freenet/web/blob/c2427b9f8345c21161194e37a875080c9a4d38ff/hugo-site/static/install.sh#L396-L420) | A cópia do site ainda não recebeu a mudança recente do core `main`. |
| Endpoint servido | `https://freenet.org/install.sh` respondeu HTTP 200 e o blob do corpo recebido foi `bdc988e7802e00f2f4cd9a907fc2916afad5f6bc`, idêntico ao mirror web e diferente do blob `d550fdeeca3baae948932e33b8ae91b7f132abc4` do instalador em `freenet-core` `main`. O header `Last-Modified` foi `Sat, 12 Dec 2026 21:38:59 GMT`. [Instalador servido](https://freenet.org/install.sh) | A versão nova do core não estava implantada no endpoint consultado. O endpoint pode mudar após esta consulta. |

## Resultado e alcance

P149 continua aberto. No instante da rechecagem, o instalador publicado ainda era a cópia antiga sem verificação por `ssh-keygen`; em hosts sem OpenSSL 3, o manifest não é autenticado e a instalação pode continuar com os hashes fornecidos pelo mesmo canal.

O core `main` integrou #6829, que torna o estado de verificação ausente explícito e permite autenticar `.sshsig` com `ssh-keygen`. Isso reduz ambiguidade para o usuário quando esse caminho é implantado, mas não fecha a lacuna de política: o próprio código e os testes-fonte preservam sucesso quando assinatura/verificador faltam. Além disso, a release `v0.2.177` consultada ainda não publica `.sshsig`. Para considerar a cadeia corrigida seria necessário exigir uma assinatura verificável no bootstrap (ou definir e comprovar outra raiz de confiança independente), publicar o asset em toda release suportada e atualizar/verificar o mirror e o endpoint do site.

O cenário continua condicionado à alteração da origem/manifest/artefatos confiados pelo bootstrap ou à quebra de uma verificação presente; não demonstra MITM genérico, comprometimento de TLS ou instalação maliciosa. Nenhum impacto ou classificação é atribuída ao runtime Ideal Mesh, que ainda não implementa rede. Não muda nota ou decisão de adoção; Gate A00 permanece pendente.

## Limites

Leitura estática dos SHAs fixados e comparação exata por Git blob do script obtido por GET somente leitura. Nenhum binário foi baixado ou executado; o instalador e os testes não foram executados. Não verifiquei novamente workflow de Pages, configuração do CDN/proxy, tráfego de deployment ou instalação por plataforma. A confirmação do endpoint é temporal e deve ser repetida antes de qualquer recomendação operacional.
