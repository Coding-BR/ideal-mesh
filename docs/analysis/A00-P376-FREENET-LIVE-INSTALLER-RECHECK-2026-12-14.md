# A00 P376 — rechecagem dos instaladores Freenet publicados

Data: 14/12/2026. Rechecagem somente leitura dos endpoints, arquivos no `main` e refs públicos consultados. Nenhum instalador, teste, build ou script foi executado.

## Objetivo, escopo e aceite

**Objetivo:** atualizar a evidência P286/P287 de correspondência entre source, mirror e instaladores servidos para o fechamento P149-C7.

**Escopo:** `install.sh` e `install.ps1` em `freenet-core/main`, `freenet/web/main` e `https://freenet.org`, por conteúdo/Git blob; sem instalar Freenet nem avaliar execução nos hosts.

**Risco:** um `Last-Modified` recente pode parecer deploy do código novo mesmo quando o corpo servido permanece antigo. Igualdade de blob também não autentica o próprio canal web.

**Interfaces afetadas:** somente documentação A00. Sem mudança em instaladores, chaves, confiança, interfaces do Ideal Mesh, ADRs, snapshots, notas ou seleção.

**Aceite:** comparar os bytes recebidos com os blobs atuais do source/mirror após normalizar CRLF para LF, registrar status HTTP e metadados do endpoint, e não tratar timestamp como prova de conteúdo. O critério fica fechado apenas para a observação instantânea de paridade; P149-C7 segue condicionado a atualização/verificação aprovada e pós-deploy.

## Refs e blobs atuais consultados

- `freenet-core/main` = `8b109141a58928089ae87b7d12d454b48278865b`; tag `v0.2.177` = `2e87dea87adbaba234f5c6a9ea64199a98fd69ad`.
- `freenet/web/main` = `54d5b0c05f5faa6ac4672d6a79afb1516c812d29`.
- `scripts/install.sh` no `core/main`: blob `d550fdeeca3baae948932e33b8ae91b7f132abc4`; contém o fallback SSHSIG descrito em P286.
- `hugo-site/static/install.sh` no `web/main`: blob `bdc988e7802e00f2f4cd9a907fc2916afad5f6bc`; não contém `.sshsig` nem `ssh-keygen`.
- `scripts/install.ps1` no `core/main` e `hugo-site/static/install.ps1` no `web/main`: ambos blob `c5f5448b199317e790ea94adc74ff404481a0289`; Authenticode e `.sig` opcional, sem `.sigset`.

## Endpoints públicos na consulta

| Endpoint | HTTP | Bytes UTF-8 normalizados | Git blob | `Last-Modified` | Paridade |
| --- | ---: | ---: | --- | --- | --- |
| `https://freenet.org/install.sh` | 200 | 61.566 | `bdc988e7802e00f2f4cd9a907fc2916afad5f6bc` | `Mon, 14 Dec 2026 18:24:51 GMT` | Igual ao mirror `web/main`; diferente do `core/main` que contém SSHSIG. |
| `https://freenet.org/install.ps1` | 200 | 23.589 | `c5f5448b199317e790ea94adc74ff404481a0289` | `Mon, 14 Dec 2026 18:24:51 GMT` | Igual ao `core/main` e ao mirror `web/main`; ainda sem `.sigset`. |

O timestamp Unix mudou desde P286, mas o hash do corpo servido continua `bdc988e…`; portanto o endpoint não recebeu o conteúdo SSHSIG do `core/main`. No Windows, o conteúdo servido permanece alinhado ao source e mirror observados, mas isso não fecha o critério de autenticação híbrida. A igualdade observada é comparação de conteúdo no instante da consulta, não prova de cadeia de confiança nem estado futuro.

## Estado de P149

- **C7 Unix:** não atendido; o endpoint serve o blob antigo, sem SSHSIG, enquanto `core/main` está no blob `d550fde…` com fallback SSHSIG. O site mirror coincide com o endpoint antigo.
- **C7 Windows:** paridade de conteúdo confirmada para o instante consultado; `P149-C3` permanece parcial e a falta de `.sigset`/testes de instalação não é resolvida.
- **C1–C6/C8:** nenhum estado alterado; continuam sujeitos à política, release, testes, recovery e revisão independente descritos em P288.

## Limites e fontes

Não houve execução do bootstrap, validação de assinatura/certificado, comparação de trust store de usuário, verificação de publicação autenticada nem teste de falha sem OpenSSL. Nenhuma mensagem foi enviada a mantenedores. P149 e Gate A00 continuam abertos.

- [`install.sh` atual no core](https://github.com/freenet/freenet-core/blob/8b109141a58928089ae87b7d12d454b48278865b/scripts/install.sh) · [`install.ps1` atual no core](https://github.com/freenet/freenet-core/blob/8b109141a58928089ae87b7d12d454b48278865b/scripts/install.ps1).
- [`install.sh` no mirror](https://github.com/freenet/web/blob/54d5b0c05f5faa6ac4672d6a79afb1516c812d29/hugo-site/static/install.sh) · [`install.ps1` no mirror](https://github.com/freenet/web/blob/54d5b0c05f5faa6ac4672d6a79afb1516c812d29/hugo-site/static/install.ps1).
- [Endpoint Unix](https://freenet.org/install.sh) · [Endpoint Windows](https://freenet.org/install.ps1) · [P288 — critérios de fechamento](A00-P288-P149-BOOTSTRAP-CLOSURE-CRITERIA-2026-12-14.md).
