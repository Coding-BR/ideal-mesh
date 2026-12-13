# A00 P184 — renovação de lease em local-hit no Freenet

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** avaliar se o [PR #6789](https://github.com/freenet/freenet-core/pull/6789) resolve a hipótese de renovação local que poderia deixar um assinante fora do mesh de atualizações, e se há evidência ponta a ponta suficiente para fechar os issues relacionados.

**Pins e estado:** no momento da consulta, o PR permanecia aberto, head `346277e82e4cd5695d2d6b2d787e18c72ee6c8d6`, com base `bb93f34b3d0143cec400cffaac84c9e43dc7c7fc`; o main consultado era `997f6ee73db9f4f6cea026e386fed5121edfb69e`. O main ainda chama `ring.subscribe(key)` incondicionalmente após registrar o downstream; a guarda proposta não está integrada. A API listava 20 check-runs para o head, 16 com conclusão `success` e quatro `skipped`; não executei os testes ou simulações.

**Escopo:** leitura estática de `register_host`, da seleção de primeiro hop, do gate de renovação, do scheduler e dos quatro novos testes; leitura da discussão de #6789 e dos issues #6579, #5892, #6808 e #5564. Interfaces afetadas: leases locais, seleção de upstream e propagação de UPDATE entre hosts Freenet. Sem alteração de código ou arquitetura do Ideal Mesh.

**Aceite:** comparar o comportamento atual e o proposto, avaliar se a hipótese bate com o sintoma relatado, conferir se os testes reproduzem a entrega de atualização entre peers e registrar custos e limites ainda abertos.

## Sintoma e mecanismo proposto

O issue #6579 relata que uma mudança enviada por um peer foi mesclada e difundida por holders perto da chave, mas não chegou por cerca de 20 minutos a um gateway que mantinha uma assinatura através de outro upstream. O gateway recebeu a mudança depois que seu próprio cliente fez PUT local. O relato menciona duas ocorrências, mas a discussão do PR afirma que os logs de campo já não estavam disponíveis e que o mecanismo não foi confirmado por trace. Portanto, o sintoma é reportado, enquanto a causa abaixo continua sendo uma hipótese estática.

A hipótese é coerente com o código: a lease dura oito minutos, e o loop tenta renová-la quando faltam até dois minutos. Uma renovação downstream ocorre aproximadamente a cada seis minutos. Antes do PR, cada local-hit chamava `ring.subscribe(key)`, que atualiza a expiração para mais oito minutos sem contactar upstream; uma sequência desses hits pode impedir que a lease entre na janela de renovação. O host então pode parar de se renovar em direção à chave e sair do subgrafo de holders que encaminha UPDATEs.

O PR altera `register_host`: depois de registrar o downstream, calcula `upstream_peer.is_none() && ring.is_subscribed(key) && reconcile_wants_renewal(key)`. Quando verdadeiro, deixa a lease viva expirar sem estendê-la, para que o scheduler a renove; sem lease viva, quando o gate recusa, ou quando um upstream respondeu à formação encaminhada, continua chamando `ring.subscribe`. O gate reutilizado é o da renovação: cliente local, acesso local recente ou downstream estritamente mais distante da chave; localização desconhecida falha de modo conservador mantendo a renovação.

## Verificação do comportamento e evidências

O main atual ainda tem o `ring.subscribe(key)` incondicional. O diff acrescenta quatro testes com tempo pausado: lease viva no local-hit que deve renovar, ausência de lease, gate que recusa e controle de formação encaminhada. Eles verificam expiração da lease e inclusão no conjunto de candidatos a renovação; não exercitam uma mudança de estado atravessando vários holders até o assinante afetado.

O texto do PR lista simulações de renovação, broadcast, relay e topologia. A discussão posterior é mais restritiva: na varredura de 11 seeds e 24 nós, assinantes perderam updates em sete de oito seeds tanto com quanto sem a mudança, por causas que mascararam o efeito. O issue #6808 registra a mistura de nós isolados por limite de conexões, GETs falhos e leases expiradas. Em seguida, um ajuste exploratório elevou o limite do gateway para 30 em dois seeds e removeu aquele isolamento; o autor disse que o gate ponta a ponta poderia então ser construído, mas a atividade mais recente não registra uma asserção aprovada demonstrando “perde no main, recebe com o PR”. Assim, a discussão não fecha a eficácia sobre o sintoma real.

**Rechecagem P186 (12/12/2026):** a atualização posterior de #6808 explica que o sweep original usava main sem o patch #6789 e deixava o gateway com o mesmo limite de cinco conexões dos peers. Nos seeds 65790011 e 65790016, configurar o gateway para 30 enquanto os peers ficam em 5 reduz os assinantes stale de 5 para 0 e elimina nós sem conexão. Isso corrige uma variável de confusão da simulação; não compara main e PR. No main com essa configuração, ainda aparecem `unlinked_hosts` (1 e 2, respectivamente), sinal candidato do mecanismo. A atividade pede agora executar o sweep com gateway 30, com e sem o patch, e transformar ambos os sinais em asserções; nenhum resultado diferencial foi publicado nesta rechecagem. Detalhes em [P186](A00-P186-FREENET-SUBSCRIPTION-SIMULATION-GATE-RECHECK-2026-12-12.md).

Há outro limite funcional na seleção. `prepare_initial_request` usa o primeiro candidato retornado por `k_closest_potentially_hosting` e, se não há candidato, pode escolher qualquer conexão. O seletor exclui peers transitórios e não prontos, mas não exige que o primeiro hop esteja estritamente mais perto da chave que o nó local. Logo, renovar a lease não garante por si só entrar no componente keyward; se o request parar em um holder mais distante cujo próprio gate não renova, parte da hipótese de #6579 pode permanecer. Isso também aparece como ponto não resolvido na discussão do PR.

## Custo e outros limites

O scheduler usa um orçamento por nó de dez tentativas a cada 30 segundos. O issue aberto #5564 documenta amostras de produção de `freenet-hosted` com mediana de 70–85 contratos precisando renovar por tick e `attempted=10` em todos os ciclos observados na hora citada; esse backlog antecede o PR. A nova regra põe leases de local-hit que antes eram continuamente estendidas no mesmo conjunto compartilhado, podendo disputar slots com leases de clientes e prolongar lapses. O aumento decorrente do PR não foi medido isoladamente; a capacidade precisa ser acompanhada antes de tratar o efeito como regressão confirmada ou ignorar o risco.

Como cobertura menor, os novos testes tratam o caso “sem lease”, mas não uma entrada expirada ainda presente no mapa. A leitura de `is_subscribed` compara `expires_at > now`, então uma entrada expirada cai no ramo que reinstala/avança a lease; não identifiquei falha estática nesse limite, apenas falta de teste direto. A discussão também observa que o gate pode mudar quando downstreams se desconectam ou o acesso local envelhece; nesse intervalo a lease pode expirar enquanto o nó ainda responde a um downstream mais próximo, até um hit reinstalá-la.

## Resultado para o Gate A00

**Correção plausível para a renovação local, mas eficácia ponta a ponta ainda não demonstrada.** O PR remove uma causa estática coerente com #5892 e com a sequência relatada em #6579. Contudo, não há trace que confirme a causa, a simulação com a asserção específica ainda era trabalho futuro na atividade consultada, a seleção não garante um primeiro hop mais próximo da chave e o scheduler já tem saturação observada em um nó.

Manter o achado aberto e não tratar #6579 como encerrado até que uma simulação isolada demonstre que um assinante perde a atualização no main e a recebe com a mudança, além de verificar o efeito no backlog/capacidade e a renovação keyward. Nenhuma exploração de segurança foi demonstrada; o risco observado é de disponibilidade/frescor de estado em aplicações que dependem de UPDATEs. Sem CVSS, adoção ou nota; matriz N/D e Gate A00 PENDENTE.

## Fontes fixadas

- [PR #6789, descrição, testes e discussão de revisão](https://github.com/freenet/freenet-core/pull/6789)
- [`register_host` no head do PR](https://github.com/freenet/freenet-core/blob/346277e82e4cd5695d2d6b2d787e18c72ee6c8d6/crates/core/src/operations/subscribe.rs#L1267-L1365) · [testes de lease adicionados](https://github.com/freenet/freenet-core/blob/346277e82e4cd5695d2d6b2d787e18c72ee6c8d6/crates/core/src/operations/subscribe.rs#L1989-L2185)
- [Gate de renovação e regra de localização](https://github.com/freenet/freenet-core/blob/346277e82e4cd5695d2d6b2d787e18c72ee6c8d6/crates/core/src/node/op_state_manager.rs#L1629-L1721) · [scheduler e cap por tick no main](https://github.com/freenet/freenet-core/blob/997f6ee73db9f4f6cea026e386fed5121edfb69e/crates/core/src/ring.rs#L3105-L3111)
- [Seleção de primeiro hop no subscribe](https://github.com/freenet/freenet-core/blob/346277e82e4cd5695d2d6b2d787e18c72ee6c8d6/crates/core/src/operations/subscribe.rs#L450-L625) · [filtro e seleção de peers](https://github.com/freenet/freenet-core/blob/346277e82e4cd5695d2d6b2d787e18c72ee6c8d6/crates/core/src/ring.rs#L4816-L4980)
- [Relato de atualização ausente #6579](https://github.com/freenet/freenet-core/issues/6579) · [mecanismo investigado #5892](https://github.com/freenet/freenet-core/issues/5892) · [limite da simulação #6808](https://github.com/freenet/freenet-core/issues/6808) · [capacidade de renovação #5564](https://github.com/freenet/freenet-core/issues/5564)
- [P173 — backoff de SUBSCRIBE/GET e limite de admissão](A00-P173-FREENET-NOTFOUND-BACKOFF-REVIEW-2026-12-12.md) · [P183 — revisão do instalador](A00-P183-FREENET-INSTALL-SSHSIG-FALLBACK-REVIEW-2026-12-12.md)
