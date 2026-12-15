# A00 P422 — revisão estática do unsubscribe no Freenet main

Data: 15/12/2026. **Análise do branch móvel; não é resultado do release P292 nem teste executado.**

## Objetivo e escopo

Detalhar o delta que P421 encontrou em Freenet main, no commit c34225a5f5d4c6cba03707f228b5000e6ae449fe (#6835). O trabalho é uma leitura estática da implementação, dos trechos de teste-fonte e do manifesto nesse commit. Não avalia segurança completa do client API, não reaudita o instalador P149 e não transfere conclusões para o pin release v0.2.177.

## O que o commit muda

O branch adiciona ContractRequest::Unsubscribe à interface do cliente. O crate freenet-stdlib do checkout do branch passa de 0.12.1 para 0.12.4. A rota responde explicitamente com o identificador do contrato e um booleano was_subscribed; uma repetição sem assinatura presente é um no-op bem-sucedido.

Para o contrato solicitado, o fluxo no client handler:

1. espera uma operação PUT subscribe=true já enfileirada para a mesma chave, evitando que ela refaça a assinatura depois do unsubscribe;
2. adquire um mutex por par (client_id, contract_id), compartilhado com os caminhos que registram listeners;
3. remove o listener que entrega notificações ao cliente;
4. apaga a demanda daquele cliente no Ring e libera o interesse local compartilhado somente se este cliente era o último detentor;
5. se o nó ficou sem uso/interest, agenda o unsubscribe upstream; quando o interesse do nó se perde, anuncia a remoção aos vizinhos;
6. devolve was_subscribed para distinguir remoção efetiva de repetição/no-op.

O lock impede que os passos de registro e remoção do mesmo cliente/contrato intercalem os estados do executor e do Ring. O próprio comentário da implementação ressalva que ele não ordena a intenção entre requests concorrentes: para garantir que um unsubscribe venha depois de um subscribe específico, o cliente precisa aguardar a resposta do Subscribe antes de enviar Unsubscribe.

## Evidência de cobertura no source

O commit acrescenta testes-fonte para: remoção de apenas um cliente entre vários; unsubscribe repetido; inscrição duplicada; unsubscribe antes da conclusão do subscribe; interesse de outro holder; renovação; GET local com subscribe; lote de interesses no disconnect; broadcast somente quando o último interesse se perde; registro em andamento; e unsubscribe sem assinatura. O teste de registro em andamento usa um runtime current-thread e o próprio comentário diz que ele não força a intercalação do lock que pode ocorrer num runtime multithread. Esses testes mostram os cenários que os autores pretendem cobrir, mas não são resultados de execução desta auditoria nem prova completa de concorrência.

## Limite residual explicitado pelo próprio código

O tipo InterestOwner::Delegate também é usado por alguns caminhos automáticos além de delegates com hold próprio. O comentário do branch identifica StateThenSubscribe e local-mode Subscribe como chamadas que não têm esse hold correspondente; a refcount de add_local_client pode permanecer sem liberação. O comentário classifica isso como comportamento preexistente. O novo unsubscribe corrige o ciclo de vida de assinaturas mantidas por clientes WebSocket; não comprova que todos os caminhos automáticos de interesse tenham ciclo completo.

## Relação com o Ideal Mesh e com P292

Esta mudança informa o papel Freenet de serviços/contratos e o ciclo de vida da API de cliente. Não fornece identidade autenticada nem transporte IP para G1; Freenet não é substituto de FIPS/rust-libp2p nesse papel. O pin comparativo continua v0.2.177. Caso o titular decida avaliar Freenet para serviço/contrato, este delta pode ser anotado como evidência do branch, mas precisa continuar separado da execução P292 no pin e da revisão de bootstrap P149.

Não há nota, peso ou seleção decorrente deste relatório. Gate A00, aprovação P408, escopo G1, P35, validação comparativa, licença/proveniência e revisão independente continuam pendentes.

## Fontes e limites

- [Commit #6835](https://github.com/freenet/freenet-core/commit/c34225a5f5d4c6cba03707f228b5000e6ae449fe) · [handler e sincronização do client API](https://github.com/freenet/freenet-core/blob/c34225a5f5d4c6cba03707f228b5000e6ae449fe/crates/core/src/client_events.rs#L75-L121) · [execução do Unsubscribe](https://github.com/freenet/freenet-core/blob/c34225a5f5d4c6cba03707f228b5000e6ae449fe/crates/core/src/client_events.rs#L2222-L2327).
- [Accounting de interesse em subscribe](https://github.com/freenet/freenet-core/blob/c34225a5f5d4c6cba03707f228b5000e6ae449fe/crates/core/src/operations/subscribe.rs#L966-L1035) · [mudança do freenet-stdlib](https://github.com/freenet/freenet-core/blob/c34225a5f5d4c6cba03707f228b5000e6ae449fe/Cargo.toml#L250) · [testes-fonte do client handler](https://github.com/freenet/freenet-core/blob/c34225a5f5d4c6cba03707f228b5000e6ae449fe/crates/core/src/client_events.rs#L3859-L4267).
- [P292 — perfil pinned](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md) · [P149/P288 — bootstrap Freenet](A00-P288-P149-BOOTSTRAP-CLOSURE-CRITERIA-2026-12-14.md) · [P421 — posição do branch](A00-P421-UPSTREAM-BRANCH-HEAD-RECHECK-2026-12-15.md).

Não executei os testes, build, benchmark, tráfego ou binaries do upstream. A revisão cobre somente o commit indicado e os trechos citados.
