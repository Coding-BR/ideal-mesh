# A00 P286 — rollout do SSHSIG no instalador Unix Freenet

Data: 14/12/2026. Gate A00 continua PENDENTE; P149 permanece aberto.

## Objetivo, escopo, risco e critérios

Verificar se a nova verificação SSHSIG do `install.sh` em `freenet-core/main` chegou à cópia servida ao público, e se o fluxo corrente de release já publica a assinatura que permitiria a hosts sem OpenSSL 3 validarem o manifesto.

Escopo: `freenet-core/main` em `fc82e81bf8f3bc5f692ffb16448d2f028b4a8eb0`, `freenet/web/main` em `54d5b0c05f5faa6ac4672d6a79afb1516c812d29`, release `v0.2.177` e uma consulta somente leitura ao endpoint `https://freenet.org/install.sh` em 14/12/2026. Critérios: identificar a política para `.sig`/`.sshsig` e ausência de verificador; conferir se o workflow atual emite e exige `.sshsig`; comparar o corpo servido com os blobs do mirror e da release.

Risco: o bootstrap é o primeiro código instalado; o `.sigset` não é consumido por ele. Não alterei código, chaves, confiança ou arquitetura. Nenhum script de instalação, teste ou build foi executado.

## Evidências

### Código atual do core

O `install.sh` em `main` tem blob Git `d550fdeeca3baae948932e33b8ae91b7f132abc4`. Ele valida `.sig` Ed25519 com OpenSSL 3 quando o arquivo está presente; `.sig` presente e inválida é fatal. Se `.sig` estiver ausente ou OpenSSL 3 não existir, tenta `SHA256SUMS.txt.sshsig` com `ssh-keygen -Y verify` e a chave, principal e namespace fixados no script. Uma `.sshsig` presente mas inválida também é fatal.

Se nenhum verificador compatível existir, ou se a release não trouxer `.sshsig`, `warn_unverified` informa que o manifest não foi autenticado e ainda retorna sucesso, seguindo para os checksums do mesmo canal. O comentário no source descreve explicitamente essa continuação. Os testes-fonte codificam tanto a recusa de assinatura inválida quanto aviso e retorno `0` quando falta `.sig` e não existe verificador SSH; eles não foram executados nesta revisão.

### Publicação de `.sshsig`

No `cross-compile.yml` em `main`, a etapa atual cria `SHA256SUMS.txt.sshsig` com `release-sshsig-sign.sh`; a lista de upload exige o arquivo, verifica sua presença no draft e uma etapa de canário exige que releases publicados listem `.sshsig`. Essa configuração da branch fornece um caminho de publicação verificável para o fallback OpenSSH, mas é evidência estática de `main`, não prova de que uma release já o executou.

A API da release pública mais recente consultada ainda aponta para `v0.2.177`, publicada em 12/12/2026. Seus assets incluem `.sig` e `.sigset`, mas não `.sshsig`. Portanto, a assinatura OpenSSH prevista no `main` ainda não aparece na release publicada examinada.

### Mirror e endpoint atualmente servidos

O `freenet/web/main` avançou para `54d5b0c`, mas `hugo-site/static/install.sh` continua com blob `bdc988e7802e00f2f4cd9a907fc2916afad5f6bc`, igual ao `install.sh` da tag `v0.2.177`. Um GET somente leitura ao endpoint retornou HTTP 200 e 61.566 bytes. Após normalizar CRLF para LF, o corpo tem o mesmo Git blob `bdc988e7802e00f2f4cd9a907fc2916afad5f6bc`.

Esse script servido não contém referência a `.sshsig`, `.sigset` ou ao novo aviso `warn_unverified`; ele somente baixa `.sig`. Com OpenSSL 3 ausente, emite aviso e continua com validação de hashes sem autenticar o manifest. Como a release `v0.2.177` publica `.sig`, a presença do arquivo não faz o script tentar o fallback OpenSSH. O endpoint coincide com o mirror e com o script da release, não com a versão atual de `freenet-core/main`.

## Resultado e pendências

P286 confirma que o fluxo SSHSIG já foi incorporado ao source e aos gates de publicação em `freenet-core/main`, mas ainda não chegou ao bootstrap Unix servido: a página serve exatamente o script antigo do release `v0.2.177`. Se uma release futura trouxer `.sshsig`, o instalador servido continuará sem tentar verificá-la até que o mirror do site seja atualizado.

Mesmo depois do rollout, o `install.sh` atual no core ainda permite prosseguir sem qualquer assinatura verificada quando não encontra OpenSSL 3 nem `ssh-keygen -Y verify`. Fechar P149 exige uma política explícita para esse caso — falhar fechado ou fornecer um verificador portátil auditável — além de sincronizar a versão aprovada do script com `freenet/web` e confirmar o endpoint após deploy. Nenhuma nota de candidato, snapshot ou ADR muda; Gate A00 continua PENDENTE. Nenhum teste ou build local foi executado.

## Fontes fixadas

- [`install.sh` no core/main](https://github.com/freenet/freenet-core/blob/fc82e81bf8f3bc5f692ffb16448d2f028b4a8eb0/scripts/install.sh#L460-L544) — prioridade `.sig`/`.sshsig` e continuação sem verificador.
- [Testes-fonte do fallback](https://github.com/freenet/freenet-core/blob/fc82e81bf8f3bc5f692ffb16448d2f028b4a8eb0/scripts/test-install-sh.sh#L646-L730) — assinatura inválida falha; ausência de assinatura/verificador avisa e continua.
- [Assinatura e upload no workflow](https://github.com/freenet/freenet-core/blob/fc82e81bf8f3bc5f692ffb16448d2f028b4a8eb0/.github/workflows/cross-compile.yml#L915-L955) e [gates/readback](https://github.com/freenet/freenet-core/blob/fc82e81bf8f3bc5f692ffb16448d2f028b4a8eb0/.github/workflows/cross-compile.yml#L1040-L1095).
- [Assets da release `v0.2.177`](https://github.com/freenet/freenet-core/releases/expanded_assets/v0.2.177) — `.sig` e `.sigset`, sem `.sshsig`.
- [`install.sh` no mirror atual](https://github.com/freenet/web/blob/54d5b0c05f5faa6ac4672d6a79afb1516c812d29/hugo-site/static/install.sh) e [endpoint consultado](https://freenet.org/install.sh) — blob `bdc988e` e resposta HTTP 200, sem verificação SSHSIG.
- [`install.sh` no release `v0.2.177`](https://github.com/freenet/freenet-core/blob/v0.2.177/scripts/install.sh) — o mesmo blob Git do script servido.
