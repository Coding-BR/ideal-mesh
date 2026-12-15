# A00 P479 — integração sintética da revisão dedicada

- **Objetivo** — executar a cadeia de observação, sondagem e revisão P462 com saídas reais do observador em guests Linux.
- **Escopo** — três pares em VMs descartáveis, controles locais no contêiner e revisão offline dos relatórios. Nenhum candidato externo será executado.
- **Riscos** — o host e o contêiner são compartilhados. Os guests são recriados entre pares e as capacidades virtuais ficam abaixo das metas. A evidência física é declaradamente sintética.
- **Interfaces** — comandos existentes `observe`, `probe`, `capacity`, `review` e `dedicated-review`, sem alteração de schemas.
- **Aceite** — verificar os três pares com controles positivos, consistência da revisão, capacidade insuficiente e rejeição de uma sondagem adulterada.
- **Reversão** — remover a extensão experimental e suas referências. Nenhuma rede do host é modificada.
- **Arquitetura** — sem mudança de arquitetura. O ensaio não aceita P35.
- **Verificação local** — os três pares passaram com controles positivos enquanto os guests estavam ativos. A revisão indicou consistência, capacidade abaixo das metas e `not_assessed`. A alteração deliberada de uma sonda foi rejeitada.
