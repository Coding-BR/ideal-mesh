# Registro de alteração — A00 P157

- **Objetivo:** conferir no `v0.2.177` se o instalador e o E2E Windows passaram a vincular a versão de `fdev.exe` à release.
- **Escopo:** documentação A00; `freenet-core` `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`; comparação de blobs e call sites Windows.
- **Resultado:** instalador e workflow são byte a byte iguais aos blobs já revisados em P152/P153 (`install.ps1` `c5f5448b…`; workflow `ea3de6ab…`). O instalador compara versão apenas de `freenet.exe`; para `fdev.exe` verifica Authenticode e copia. O E2E Windows aceita qualquer semver em `fdev.exe`, sem igualdade a `EXPECTED_VER_BASE`. Os artefatos assinados de duas versões distintos já constam em P153.
- **Riscos e limites:** lacuna de vínculo/coerência permanece; replay no fallback continua condicionado à alteração de asset/manifesto e ausência de assinatura do manifesto. Nenhum downgrade ou divergência em instalação foi observado.
- **Interfaces/arquitetura:** nenhuma interface Ideal Mesh alterada; sem mudança de arquitetura ou snapshot.
- **Critérios de aceite:** blobs atuais comparados com fonte anterior e mirror; Authenticode, validação de versão e assert E2E separados sem confundir assinatura com versão.
- **Verificação executada:** leitura estática e consultas read-only à API GitHub. Nenhum binário, teste, workflow ou instalador executado.
