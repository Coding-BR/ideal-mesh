# A00 P192 — rechecagem do merge e rollout SSHSIG do Freenet

Data: 12/12/2026 (America/Sao_Paulo; consultas após 00:00 UTC de 13/12).

## Objetivo e aceite

Resolver a divergência de estado visível da PR #6826 e revalidar se a verificação SSHSIG que entrou no instalador de `freenet-core` chegou à release e ao instalador shell servido. O aceite é identificar o estado integrado e separar código no `main` de artefatos/deployment públicos, sem tratar o merge isolado como fechamento de P149.

## Escopo e método

Leitura estática das abas da PR #6826, commit atual do `main`, `scripts/install.sh`, release mais recente e lista completa de assets, fonte atual do instalador no repositório `freenet/web` e resposta HTTPS de `https://freenet.org/install.sh`. A resposta do endpoint foi lida como bytes e decodificada apenas para calcular tamanho/hash e procurar marcadores; nenhum script, binário, teste ou instalador foi executado. A API REST pública recusou a consulta por limite de requisições e o host `raw.githubusercontent.com` recusou conexão nesta sessão; a lista de assets foi obtida da página pública expandida da release e a fonte do site foi consultada pela interface web do GitHub.

## Evidências

| Fronteira | Evidência atual | Conclusão limitada |
|---|---|---|
| Estado da PR #6826 | A aba de conversa ainda mostra **Open**; as abas Files changed e Checks mostram **Merged**, em 13/12, com 23 checks e commits `5c3fb96`/`fd2eeca`. O `main` servido está em `825ee447`; seu commit tem como pai o merge `c5f6a27`. | O merge está integrado. O marcador “Open” na conversa é inconsistente com a aba de merge e com a linhagem do `main`; não é evidência de que a alteração esteja fora do código atual. |
| Instalador core | Em `scripts/install.sh` no `main` `825ee447`, há chave SSH Ed25519 pinada, namespace/principal `freenet-release` e verificação de `.sshsig` via `ssh-keygen -Y verify` se não houver OpenSSL 3. O mesmo código retorna sucesso com aviso se faltar `.sshsig`, ou se nenhum verificador estiver disponível. | A alternativa SSHSIG foi integrada, mas a política continua permissiva em releases sem o asset ou sem backend compatível. O hash do manifest, isoladamente, não autentica a origem. |
| Release pública | A lista expandida da release mais recente continua em `v0.2.177`, publicada em 12/12 às 17:45 UTC. Entre os 18 assets estão `SHA256SUMS.txt.sig` e `.sigset`; não há `SHA256SUMS.txt.sshsig`. A publicação precede a integração da PR. | A versão mais recente não exercita a alternativa SSHSIG. Em host sem OpenSSL 3, esse caminho cai no aviso e continua sem autenticar o manifest por SSHSIG. |
| Fonte do instalador no site | A página do arquivo `freenet/web` em `main` não contém `sshsig`. | O repositório do site ainda não incorporou o caminho SSHSIG visto no core. |
| Endpoint servido | `https://freenet.org/install.sh` respondeu HTTP 200, `application/x-sh`, 61.566 bytes. SHA-256 após normalização CRLF→LF: `f2f0f77e4f2dbafd3a752e21056255a34411d5341e53d05cfeaf248256b9ab72`, igual ao valor registrado em P187. A resposta não contém `sshsig` nem `ssh-keygen -Y verify`. | O script shell público segue sem a alteração do core; a medição atual confirma o estado já observado em P187. |

## Resultado e estado do Gate A00

**Merge confirmado; rollout e política de fallback ainda não fecham P149.** A alteração entrou no `main`, porém não está na release publicada nem no script shell servido. Mesmo quando o core for publicado, a implementação atual aceita continuar sem assinatura SSHSIG quando o asset ou verificador não está disponível. A alternativa `.sigset` usada pelo updater Rust também não é consumida pelo instalador shell.

P149 permanece aberto. Para reavaliá-lo, é necessário observar uma release com `.sshsig`, revisar a política sem asset/backend no core e confirmar a implantação do script do site. A cópia Windows não foi consultada nesta rodada; P152 continua sendo sua evidência histórica. Nenhuma conclusão sobre ataque, comprometimento do canal ou instalação executada.

Sem alteração no Ideal Mesh, em ADRs ou snapshots. Notas da matriz permanecem N/D, revisão humana pendente e Gate A00 PENDENTE. Sem teste, build, execução de script ou instalação.

## Fontes

- [PR #6826 — conversa](https://github.com/freenet/freenet-core/pull/6826)
- [PR #6826 — arquivos e estado de merge](https://github.com/freenet/freenet-core/pull/6826/files)
- [Commit atual do instalador core, `825ee447`](https://github.com/freenet/freenet-core/blob/825ee447e15542ae51708069682b24802a01a0cb/scripts/install.sh)
- [Commit atual do `main`](https://github.com/freenet/freenet-core/commit/825ee447e15542ae51708069682b24802a01a0cb)
- [Release atual `v0.2.177`](https://github.com/freenet/freenet-core/releases/tag/v0.2.177)
- [Lista expandida dos 18 assets de `v0.2.177`](https://github.com/freenet/freenet-core/releases/expanded_assets/v0.2.177)
- [Fonte atual do instalador shell no `main` de `freenet/web`](https://github.com/freenet/web/blob/main/hugo-site/static/install.sh)
- [Instalador shell servido](https://freenet.org/install.sh)
- [P149 — análise original do downgrade](A00-P149-FREENET-BOOTSTRAP-INSTALLER-SIGNATURE-DOWNGRADE-REVIEW-2026-12-12.md) · [P187 — rechecagem anterior de deployment](A00-P187-FREENET-SSHSIG-MERGE-LIVE-DEPLOYMENT-RECHECK-2026-12-12.md)
