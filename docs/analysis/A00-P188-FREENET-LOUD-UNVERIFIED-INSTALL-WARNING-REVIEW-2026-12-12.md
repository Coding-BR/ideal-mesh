# A00 P188 — aviso de instalação sem assinatura no bootstrap Freenet

Data: 12/12/2026, 21:47 (America/Sao_Paulo; consulta upstream às 00:47 UTC de 13/12).

## Objetivo e escopo

Reavaliar o achado P149 diante do PR Freenet [#6829](https://github.com/freenet/freenet-core/pull/6829), que altera o instalador shell para avisar claramente quando não consegue autenticar o manifest de release.

**Fonte fixada:** base `c5f6a27ac3edb3d37284f4fe73795a2d46043dfc`; cabeça observada `cb16e61c67bfe32012e32ca230949d1b860135a9`. Leitura estática via GitHub API da PR e dos dois arquivos do diff atual (`scripts/install.sh` e `scripts/test-install-sh.sh`). O segundo commit da cabeça restaurou dois testes de Gate B/release à versão da base; portanto, o diff agregado atual permanece nos dois scripts do instalador.

**Limites:** não executei instalador, script, teste, shellcheck, build, download de release nem instalação. Os resultados de testes/mutation checks descritos pelo autor não foram reproduzidos. Checks da cabeça no instante consultado: 18 no total — 8 concluídos com sucesso, 3 pulados, 7 em andamento e nenhum com falha. Uma reconsulta posterior foi limitada pela API; esse número é uma fotografia, não o estado final da PR.

## Mudança observada

| Caminho | Comportamento no head `cb16e61` | Consequência |
|---|---|---|
| `.sig` presente e OpenSSL 3 disponível | Verifica a assinatura Ed25519; assinatura presente, vazia ou inválida continua fatal. | Preserva a autenticação Ed25519 quando o asset chega e o verificador está disponível. |
| `.sig` ausente ou não baixável | O erro de download vira aviso e o dispatcher tenta `ssh-keygen -Y verify` para `.sshsig`, inclusive se OpenSSL 3 estiver instalado. | A ausência/degradação do asset raw deixa de ser fatal em todos os hosts. |
| `.sshsig` presente e verificável | Valida com chave, namespace e principal fixados; assinatura rejeitada é fatal. | Pode autenticar o manifest quando o caminho raw não está disponível. |
| Nenhuma assinatura/verificador utilizável | Imprime `The release signature was NOT verified`, explica que o checksum não autentica a lista e fornece pacotes sugeridos por plataforma; retorna sucesso e continua a instalação. | A mensagem melhora bastante, mas a política ainda aceita instalar binários sem autenticidade criptográfica do manifest. |

O teste-fonte novo cobre expressamente OpenSSL 3 com `.sig` ausente e sem verificador SSH: deve imprimir o aviso e continuar. Também cobre fallback `.sshsig`, casos de assinatura presente inválida e fluxo com downloads stubados. Isso descreve a intenção testada no código, não valida execução independente.

## Avaliação de risco e decisão A00

O PR melhora a informação entregue ao operador: deixa explícito que a release não foi autenticada, que o SHA-256 é comparado com uma lista sem assinatura confiável e que a instalação continuará. O aviso não muda a propriedade de segurança: se o `.sig` não chega e não há uma `.sshsig` verificável, a função retorna sucesso e o script baixa/extrai o binário. Em particular, falha transitória ao baixar `.sig` agora pode degradar um host com OpenSSL 3 até o caminho de checksum não autenticado quando `.sshsig` também não está disponível/verificável.

Não observei artefato malicioso, ataque, quebra de TLS ou comprometimento do canal. A conclusão é sobre a política de fallback, não sobre exploração demonstrada. A PR permanece aberta na cabeça consultada; portanto, mudança proposta e checks incompletos não são comportamento de release integrada.

Há também duas mensagens/comentários que merecem alinhamento: o comentário junto ao download diz que SSHSIG só é usado quando OpenSSL 3 está ausente, mas o dispatcher também usa esse fallback quando `.sig` falta; e a mensagem do helper de `.sshsig` ausente atribui a ausência a OpenSSL 3 não encontrado, embora esse helper possa ser chamado depois de OpenSSL 3 ter sido encontrado e `.sig` faltar. Não mudam a decisão criptográfica, mas podem confundir diagnóstico operacional.

**Decisão:** P149 continua aberto. O aviso é uma mitigação de transparência para operadores; não fecha o requisito de autenticação do bootstrap nem justifica adoção. Sem nota/CVSS, matriz N/D, revisão humana pendente e Gate A00 PENDENTE. Nenhuma mudança de arquitetura Ideal Mesh; ADRs e snapshots inalterados.

## Fontes fixadas

- [PR #6829 e descrição do comportamento pretendido](https://github.com/freenet/freenet-core/pull/6829)
- [Checks da PR](https://github.com/freenet/freenet-core/pull/6829/checks)
- [`install.sh` na cabeça `cb16e61`](https://github.com/freenet/freenet-core/blob/cb16e61c67bfe32012e32ca230949d1b860135a9/scripts/install.sh#L464-L544)
- [Download das assinaturas e chamada do verificador](https://github.com/freenet/freenet-core/blob/cb16e61c67bfe32012e32ca230949d1b860135a9/scripts/install.sh#L1422-L1438)
- [Testes-fonte do instalador](https://github.com/freenet/freenet-core/blob/cb16e61c67bfe32012e32ca230949d1b860135a9/scripts/test-install-sh.sh)
- [Gate B na base integrada `c5f6a27`](https://github.com/freenet/freenet-core/blob/c5f6a27ac3edb3d37284f4fe73795a2d46043dfc/.github/workflows/cross-compile.yml#L1526)
- [P149 — achado original](A00-P149-FREENET-BOOTSTRAP-INSTALLER-SIGNATURE-DOWNGRADE-REVIEW-2026-12-12.md)
- [P187 — rollout SSHSIG e instalador servido](A00-P187-FREENET-SSHSIG-MERGE-LIVE-DEPLOYMENT-RECHECK-2026-12-12.md)
