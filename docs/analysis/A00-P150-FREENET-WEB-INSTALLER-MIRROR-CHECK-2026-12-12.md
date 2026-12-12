# A00 P150 — conferência do mirror do instalador no repositório web Freenet

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** verificar se o arquivo `install.sh` presente no repositório público do site reproduz a política de assinatura descrita em P149 para o commit Freenet fixado.

**Escopo:** comparação somente leitura entre `freenet/freenet-core` commit `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`, caminho `scripts/install.sh`, e `freenet/web` branch `main` observado em `5832f4ddb4becf17e7d53c3237326e6d8f4b482d`, caminho `hugo-site/static/install.sh`. O `git ls-remote` e o HEAD do clone coincidiram nesse SHA. Nenhum script ou conteúdo do clone foi executado.

**Riscos do método:** branch `main` é móvel; a observação é um snapshot de 12/12/2026. A URL `https://freenet.org/install.sh` não pôde ser lida pela ferramenta web, e não houve resolução DNS/HTTP/TLS nem inspeção de configuração de deploy.

**Interfaces e impacto:** cópia do instalador no source do site, verificação Ed25519 e instalação inicial de `freenet`/`fdev`. Sem alteração de código Ideal Mesh, protocolo ou arquitetura.

**Aceite:** verificar a versão do branch, identidade/hash dos arquivos, diferenças de conteúdo e estado da rotina de autenticação; separar repositório público de deployment efetivo.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Pin do repositório web | `git ls-remote` retornou `5832f4ddb4becf17e7d53c3237326e6d8f4b482d` para `refs/heads/main`; o HEAD do clone raso correspondeu. O commit reporta data `2026-12-12`. | A conclusão identifica a branch pública no instante observado; não presume que esse commit esteja deployado. |
| Hash e diferenças gerais | SHA-256 de `scripts/install.sh` no checkout core: `1d28ba29a7411bd3641a189c5f345c2623e17af7564406d578dc5065b32d1359`. SHA-256 de `hugo-site/static/install.sh` no clone web: `7790de7fef907529a67d4d4db876f3eb5c765c94334e85ea997cf1e835db0754`. `git diff --no-index` registra 124 inserções e 38 remoções, principalmente em instruções de PATH e mensagens de serviço/encerramento. | Os arquivos não são idênticos byte a byte; a cópia do site evoluiu. As diferenças listadas não alteram os blocos de autenticação e download descritos abaixo. |
| Rotina de assinatura | O diff tem primeiro hunk em torno da linha 531 do script core, após a rotina de assinatura (`scripts/install.sh` linhas 312–440). O arquivo do web repo conserva a chave Ed25519 fixa, a busca de OpenSSL 3 e o caminho que avisa e retorna sucesso sem verificar assinatura se não encontra o backend. | O fallback de P149 continua presente no arquivo estático atual do repositório web; a divergência entre assinatura Ed25519 legacy e `.sigset` híbrido também permanece. |
| Baixa e checksums | O diff não contém hunk na rotina de download/verificação dos assets do core (`scripts/install.sh` linhas 1205–1263; no mirror, deslocada pelas inserções anteriores). A cópia do site ainda baixa `SHA256SUMS.txt` e `.sig`, chama `verify_manifest_signature` e confere os hashes de `freenet` e `fdev`. | O comportamento de bootstrap relatado em P149 não foi removido no mirror. Checksum continua sem autenticar origem quando a assinatura é ignorada. |
| Conteúdo servido | O script core comenta que o arquivo web é servido em `freenet.org/install.sh`, mas o endpoint não foi acessível pela ferramenta web. Nenhum workflow de deployment ou prova de publicação foi consultado neste recorte. | Não se conclui que `freenet.org` serve exatamente esse blob/SHA nem que um usuário recebe esse conteúdo agora. |

## Resultado e classificação

**Persistência do fallback confirmada no source mirror público; deployment não verificado.** A cópia `hugo-site/static/install.sh` no `main` observado possui a mesma falha de política registrada em P149: OpenSSL 3 disponível leva a assinatura legacy Ed25519; sem o backend, o script emite avisos e retorna sucesso sem verificar a assinatura, mantendo somente a coerência de checksum.

O arquivo do site difere do arquivo no commit core em instruções e mensagens do instalador, mas não nas rotinas de autenticação/baixa examinadas. Isso prova que a lacuna também está no source público do site naquele SHA; não prova qual conteúdo é servido por `freenet.org`, frequência de publicação ou se algum usuário recebeu o script.

## Limites e próximos passos

- Relacionar o workflow/deploy do site ao commit observado e obter o artefato efetivamente servido, caso essa evidência esteja publicamente acessível.
- Manter recomendação P149 de falha fechada ou verificador portátil e de alinhar a política do bootstrap ao updater.
- Nenhum script, teste, build, download de release, instalação, tráfego ou endpoint foi executado/observado. Sem CVSS, pontuação ou decisão de adoção.
- Matriz N/D e Gate A00 PENDENTE. Sem mudança de ADR, snapshot ou arquitetura.

## Fontes fixadas

- [Mirror no commit observado do repositório web](https://github.com/freenet/web/blob/5832f4ddb4becf17e7d53c3237326e6d8f4b482d/hugo-site/static/install.sh)
- [Instalador no commit Freenet auditado em P149](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/scripts/install.sh)
- [P149 — análise da assinatura no bootstrap](A00-P149-FREENET-BOOTSTRAP-INSTALLER-SIGNATURE-DOWNGRADE-REVIEW-2026-12-12.md)
