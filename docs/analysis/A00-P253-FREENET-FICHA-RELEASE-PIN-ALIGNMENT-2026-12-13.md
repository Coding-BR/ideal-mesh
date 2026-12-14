# A00 P253 — alinhamento do release-base da ficha Freenet

Data: 13/12/2026.

## Objetivo e escopo

Corrigir a identificação do release-base no cabeçalho de `FICHA-FREENET.md`. O campo ainda colocava `v0.2.176` como baseline principal, apesar de P210 e P215–P217 terem rechecado `v0.2.177` e de o SBOM nativo Linux corresponder a essa versão.

Escopo: conferir a ficha e os relatórios P210/P215/P216/P217/P252; atualizar o cabeçalho da ficha e seus índices. O risco é misturar pin de release com ponteiro móvel de branch. Critério de aceite: `v0.2.177`/SHA `725d894a545d5c80abed12f53253413d800f336f` aparece como release-base atual da ficha, `v0.2.176` permanece identificado como histórico e `main`/SHA `50ebd687ca3ef9cf9075032af3328b58d05c49bf` permanece explicitamente separado como rechecagem de branch observada em P252.

## Resultado

A ficha agora identifica `v0.2.177` como release-base; a versão `v0.2.176` continua como contexto das primeiras revisões P0/P1/P5/P25. A revisão de `main` em `50ebd68` é um ponteiro consultado em 13/12/2026 e não substitui o pin de release nem prova que o branch seja equivalente ao release.

Não houve nova análise de código upstream, execução, build, teste, alteração de nota ou escolha de dependência. Gate A00 permanece PENDENTE. Sem mudança de arquitetura.
