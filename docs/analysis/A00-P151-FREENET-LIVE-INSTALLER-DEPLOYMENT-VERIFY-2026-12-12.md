# A00 P151 — verificação do instalador Freenet servido ao vivo

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** fechar o limite de deployment deixado por P150, comparando o script obtido de `https://freenet.org/install.sh` com o source mirror e com a evidência do deploy GitHub Pages.

**Escopo:** resposta HTTPS do endpoint consultado em 12/12/2026; `freenet/web` `main` no commit `5832f4ddb4becf17e7d53c3237326e6d8f4b482d`; workflow `deploy.yml` e execução `48989853615`; configuração Pages do repositório. A resposta foi guardada como texto em diretório temporário, hasheada e comparada; nenhum comando do script foi executado.

**Riscos do método:** o endpoint é móvel e a observação vale para a hora da consulta. Não houve instalação, avaliação de todas as plataformas, teste de assinatura/tampering ou inspeção do conteúdo após o download por um usuário diferente.

**Interfaces e impacto:** entrega pública do bootstrap, instalação dos binários `freenet` e `fdev`, GitHub Pages e domínio `freenet.org`. Sem mudança de arquitetura ou protocolo Ideal Mesh.

**Aceite:** obter resposta HTTPS válida, confirmar deploy do commit fonte ao Pages e comparar todo o conteúdo ao arquivo estático do source mirror, não apenas trechos selecionados.

## Evidências

| Fronteira | Evidência | Conclusão limitada |
|---|---|---|
| Resposta do domínio | `curl.exe --proto '=https' --tlsv1.2 -fsSL` recebeu HTTP `200`; URL efetiva `https://freenet.org/install.sh`; `ssl_verify_result=0`. SHA-256 do arquivo recebido: `f2f0f77e4f2dbaf3a752e21056255a34411d5341e53d05cfeaf248256b9ab72`. | O conteúdo do instalador foi observado no endpoint HTTPS com validação TLS bem-sucedida na consulta. Isso não comprova comportamento em outras datas ou redes. |
| Correspondência com source | SHA-256 do `hugo-site/static/install.sh` no clone web: `7790de7fef907529a67d4d4db876f3eb5c765c94334e85ea997cf1e835db0754`. Texto integral da resposta e do arquivo source ficou igual após normalizar `CRLF` para `LF`; as diferenças de bytes são line endings. | O script atualmente servido corresponde integralmente ao source mirror no commit observado, salvo normalização de finais de linha. |
| Deploy e domínio | O workflow público `deploy.yml` dispara em push para `main`, constrói `hugo-site/public`, sobe artifact de Pages e executa `actions/deploy-pages`. `gh run view` indica execução `48989853615`, event `push`, head SHA `5832f4d…`, `build` e `deploy` concluídos com sucesso. A API Pages informa `status=built`, `cname=freenet.org`, `public=true`, domínio verificado e HTTPS enforced. | Há evidência pública de que o commit do source mirror foi publicado pelo workflow ao GitHub Pages configurado para o domínio observado. O hash obtido diretamente do endpoint fecha a ligação entre esse source e o script servido. |
| Política efetivamente servida | A resposta contém a chave Ed25519 fixa, usa `SHA256SUMS.txt.sig` e, se `find_openssl_v3` não encontra OpenSSL 3, avisa que está pulando a validação e retorna sucesso. A rotina então segue para os hashes do manifest e os archives. | A condição de confiança mais fraca de P149 não é apenas uma possibilidade do source: está presente no arquivo servido no momento observado. Com OpenSSL 3, o bootstrap ainda valida apenas Ed25519, abaixo do `.sigset` híbrido exigido pelo updater Rust. |

## Resultado e classificação

**Fallback de assinatura confirmado no instalador publicamente servido.** O arquivo obtido de `freenet.org` corresponde ao source `hugo-site/static/install.sh` do commit `5832f4d` implantado com sucesso. Sem OpenSSL 3, a execução do instalador aceita continuar após aviso e não autentica o manifest; com o backend, autentica somente com Ed25519. O updater Rust posterior exige o `.sigset` com Ed25519 e ML-DSA-87, mas não protege a primeira instalação do bootstrap shell.

Isso confirma uma lacuna de integridade de supply chain no instalador público. A condição prática requer ausência do OpenSSL 3 para eliminar a assinatura, ou quebra da chave Ed25519 para contornar a verificação presente; no caminho sem assinatura, comprometer a origem/canal que entrega manifest e archive permitiria que um checksum alterado continuasse consistente. Nenhum ataque, comprometimento de TLS ou instalação de arquivo malicioso foi observado.

## Recomendação e limites

- Alterar o bootstrap para falhar fechado se não puder validar a assinatura, ou usar um verificador portátil auditado que aplique a política `.sigset` adequada. Não tratar checksum do mesmo canal como autenticação de origem.
- Atualizar source do core e site em conjunto e verificar uma nova resposta servida depois do deploy antes de recomendar o instalador.
- Nenhum script, teste, build ou instalação foi executado; apenas a resposta textual foi lida e hasheada. Sem CVSS, nota ou decisão de adoção.
- Matriz N/D, revisão humana pendente e Gate A00 PENDENTE. Sem mudança de ADR, snapshot ou arquitetura.

## Fontes fixadas

- [Instalador servido](https://freenet.org/install.sh)
- [Source mirror em `freenet/web` no commit observado](https://github.com/freenet/web/blob/5832f4ddb4becf17e7d53c3237326e6d8f4b482d/hugo-site/static/install.sh)
- [Execução de deploy `48989853615`](https://github.com/freenet/web/actions/runs/48989853615)
- [Configuração pública do GitHub Pages](https://api.github.com/repos/freenet/web/pages)
- [P149 — análise da política de assinatura do bootstrap](A00-P149-FREENET-BOOTSTRAP-INSTALLER-SIGNATURE-DOWNGRADE-REVIEW-2026-12-12.md)
- [P150 — comparação do source mirror](A00-P150-FREENET-WEB-INSTALLER-MIRROR-CHECK-2026-12-12.md)
