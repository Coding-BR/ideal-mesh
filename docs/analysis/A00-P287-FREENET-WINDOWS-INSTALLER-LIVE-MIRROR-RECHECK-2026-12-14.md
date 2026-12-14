# A00 P287 — rechecagem do instalador Windows servido

Data: 14/12/2026. Gate A00 continua PENDENTE; P149 segue aberto para bootstrap sem `.sigset`.

## Objetivo, escopo, risco e critérios

Verificar se o script Windows servido no domínio público corresponde ao source/mirror que P285 examinou. A igualdade de script é necessária para aplicar ao caminho efetivamente distribuído as conclusões estáticas de Authenticode; ela não demonstra que uma instalação foi executada.

Escopo: `scripts/install.ps1` no `freenet-core/main` em `fc82e81bf8f3bc5f692ffb16448d2f028b4a8eb0`, `hugo-site/static/install.ps1` em `freenet/web/main` (`54d5b0c05f5faa6ac4672d6a79afb1516c812d29`) e GET somente leitura de `https://freenet.org/install.ps1` em 14/12/2026. Critérios: comparar conteúdo por Git blob após normalizar line endings e conferir presença do fluxo Authenticode e ausência de `.sigset`.

Risco: confiança no instalador Windows depende do conteúdo publicado e das verificações que ele executa. Não alterei script, chaves, confiança ou arquitetura. Nenhum instalador, teste ou build foi executado.

## Evidências

O endpoint respondeu HTTP 200 com `Content-Type: application/octet-stream`, `Last-Modified: Mon, 14 Dec 2026 06:06:34 GMT` e 23.589 bytes. Após decodificar UTF-8 e normalizar CRLF para LF, o corpo tem Git blob `c5f5448b199317e790ea94adc74ff404481a0289`. Esse hash coincide com `scripts/install.ps1` no core `main` e com `hugo-site/static/install.ps1` no `freenet/web/main`.

O conteúdo comparado inclui `Get-AuthenticodeSignature` e a função `Verify-ManifestSignature`, e não contém `.sigset`. Portanto, o script efetivamente servido é o mesmo examinado em P285: com OpenSSL 3+ verifica o `.sig` Ed25519 do manifesto; sem esse backend, avisa e continua, mas ainda exige Authenticode válido, timestamp e CN `Freenet Project Inc` nos executáveis extraídos. Essa é uma verificação distinta da assinatura híbrida do updater.

A correspondência de blobs confirma o deploy de conteúdo nesse instante; não valida a cadeia de certificados no computador de usuário, não testa o fluxo de instalação e não garante estado futuro do endpoint. O job Windows da release `v0.2.177` e seus logs são a evidência de CI referida em P285, não uma execução deste script servido.

## Resultado e pendências

P287 confirma que a cópia Windows servida, após normalização de line endings, corresponde ao mesmo Git blob do source fixado e do mirror atual. A diferença de distribuição observada no Unix em P286 não se aplica ao script PowerShell nesta consulta.

P149 permanece aberto porque a cópia servida não consome `.sigset`; em hosts sem OpenSSL, a autenticidade do executável depende do Authenticode. Ainda faltam execução independente em versões de PowerShell suportadas, verificação de comportamento em host sem OpenSSL e decisão sobre adoção do trust set híbrido no bootstrap. Nenhuma nota, seleção, snapshot ou ADR muda; Gate A00 continua PENDENTE. Nenhum teste ou build local foi executado.

## Fontes fixadas

- [`scripts/install.ps1` no core/main](https://github.com/freenet/freenet-core/blob/fc82e81bf8f3bc5f692ffb16448d2f028b4a8eb0/scripts/install.ps1) — SHA do blob `c5f5448b199317e790ea94adc74ff404481a0289`.
- [`install.ps1` no mirror atual](https://github.com/freenet/web/blob/54d5b0c05f5faa6ac4672d6a79afb1516c812d29/hugo-site/static/install.ps1) — mesmo Git blob.
- [Endpoint consultado](https://freenet.org/install.ps1) — HTTP 200, 23.589 bytes, mesmo blob normalizado.
- [Job Windows da release `v0.2.177`](https://github.com/freenet/freenet-core/actions/runs/49001803660/job/150720069285) — assinatura e verificação Authenticode dos executáveis no runner.
