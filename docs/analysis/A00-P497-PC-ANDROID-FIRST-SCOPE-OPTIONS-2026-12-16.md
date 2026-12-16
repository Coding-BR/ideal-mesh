# P497 — opções para iniciar pelo PC e Android

Proposta para decisão do titular em 16/12/2026. O titular pediu revisão do escopo P493 e informou que ainda não há bancada P35 definida. Nenhuma opção está aprovada.

**Atualização P500** — o titular escolheu a opção A para a ordem do piloto, condicionada à aprovação A00 e ao aceite P35. Os demais critérios e a autorização de rede continuam pendentes. Consulte o [registro da decisão](../changes/a00-p500-owner-pc-android-sequence-2026-12-16.md).

## Viabilidade

Um PC e um smartphone Android na mesma LAN podem servir ao primeiro ensaio de troca de mensagens. A sonda P495 confirmou instalação e desenho nativo no Android conectado ao ADB. Ela não abriu sockets nem testou comunicação pelo protocolo.

## Caminhos

| Opção | Primeiro marco | Consequência |
|---|---|---|
| A — PC–Android após A00 | Usar a fundação selecionada e aprovada para demonstrar troca bidirecional na LAN antes do aceite completo G1. | A00 e P35 continuam necessários à seleção. Revisar P419 para autorizar o marco móvel nessa ordem. |
| B — piloto independente | Propor uma demonstração local separada do produto, com dados sintéticos, antes da seleção A00. | Exige escopo, revisão de segurança e autorização específica de rede. Não seleciona fundação nem satisfaz G1, P35 ou M1. Registrar ADR se mudar a fronteira normativa. |
| C — sequência P493 | Concluir A00 e demonstrar dois peers Linux antes do ensaio móvel. | Mantém a ordem proposta em P493. |

## Recomendação para discussão

A opção A prioriza a experiência PC–Android sem dispensar a revisão da fundação. Se a prioridade for uma demonstração anterior à seleção, a opção B precisa de uma decisão própria e de revisão do desenho antes da implementação.

Para qualquer opção, definir previamente o ambiente autorizado e as condições de autenticação e proteção das mensagens. O primeiro aceite proposto é uma mensagem sintética em cada direção, estado de conexão visível e encerramento dos recursos ao fechar o aplicativo. A avaliação completa de G1 e M1 permanece separada.

## Decisões abertas

- Escolher A, B ou C e ajustar o escopo conforme necessário.
- Revisar D1–D8 de P419 e os critérios P408. O titular ainda não os aprovou.
- Definir a bancada P35 e encaminhar a revisão independente. Um PC e um smartphone não comprovam automaticamente os requisitos da bancada.
- Autorizar explicitamente o ambiente e o ensaio de rede antes de executá-lo.

Este documento não altera a SPEC, o ADR-0005 ou os gates. Não seleciona dependência e não autoriza execução.
