# A00 P186 — rechecagem do gate de simulação de assinaturas Freenet

Data: 12/12/2026.

## Objetivo e escopo

Rechecar o estado público do PR [#6789](https://github.com/freenet/freenet-core/pull/6789) e do issue [#6808](https://github.com/freenet/freenet-core/issues/6808), que surgiu durante a tentativa de demonstrar que a correção de renovação local-hit muda a entrega de UPDATE. Complementa P184; não reabre a análise estática do código nem altera o resultado anterior sobre o mecanismo.

**Pins consultados:** Freenet main `c5f6a27ac3edb3d37284f4fe73795a2d46043dfc`; head da #6789 `346277e82e4cd5695d2d6b2d787e18c72ee6c8d6`. Main e head permanecem nesses commits; PR aberta. Issue #6808 permanece em Todo. Leitura da atividade pública em 12/12/2026; nenhum branch de exploração foi baixado e nenhum código ou teste foi executado.

## Correção do diagnóstico da simulação

O issue #6808 explica que o sweep exploratório inicial usou main mais os commits de diagnóstico, sem o código da #6789. O gateway herdava o mesmo limite de cinco conexões dos peers. Nos oito seeds reportados, 18 assinantes stale terminaram sem qualquer conexão de anel (`ever_connected=false`): oito falhas de GET-with-subscribe, cinco leases que expiraram porque o loop ignora nós sem conexões e cinco nós isolados que se classificaram trivialmente como raiz. Esse conjunto não é evidência de regressão causada pela #6789 nem um teste válido do efeito de sua correção.

O controle posterior elevou apenas o limite do gateway para 30, mantendo o limite dos peers em 5. Nos seeds 65790011 e 65790016, o autor informa que os cinco stale subscribers de cada seed caíram para zero e que também desapareceram nós com zero conexões. Isso remove o fator de isolamento do setup nesses casos. No main, porém, ainda aparecem `unlinked_hosts`: um no seed 65790011 e dois no seed 65790016. O autor identifica esse contador como o sinal direcionado pelo patch.

Esse controle ainda não mede a diferença da #6789. A própria atualização propõe como próximo passo rodar o sweep com gateway 30, com e sem a mudança, e criar asserções para stale subscribers e `unlinked_hosts`. Não há resultado publicado dessa comparação nem teste automatizado que falhe em main e passe no head. Os números são relatos do autor do PR, não reproduções independentes.

## Estado da revisão e lacunas

A PR continua aberta. Sua atualização diz que foi adiada para depois do patch freeze de 13/12 porque o gate exigido — uma simulação em que o assinante perde UPDATE em main e o recebe com a mudança — não foi atingido. A atualização posterior corrige a configuração do teste em dois seeds e identifica `unlinked_hosts` no main, mas não informa uma comparação pareada com o patch nem altera o estado da PR.

O sinal local-hit precisa ser medido com seeds idênticos e limites explícitos. A configuração revisada deve impedir nós isolados pelo gateway e verificar, separadamente, entrega de UPDATE e vínculo upstream dos hosts relevantes. O resultado deve incluir contagens de GET falhos e assinantes sem lease/conexão, para que falhas independentes não sejam contadas como efeito do patch. O primeiro hop ainda não tem garantia estática de progresso estrito em direção à chave, limite que P184 já registrou.

O custo potencial também permanece. O issue #5564 reporta para `freenet-hosted` mediana de 70–85 renovações pendentes por tick de 30 segundos e `attempted=10` em todos os ciclos amostrados na hora citada. O PR estima até cerca de 1,7% de renovações adicionais por tick em hora típica e 9% na mais ocupada, com cap já atingido em 117 de 120 ticks. São dados publicados pelo mantenedor, não medidos nesta auditoria. Saturação antecede a PR; a mudança pode adicionar demanda ao mesmo limite e precisa ser avaliada junto com a correção de entrega.

## Resultado para o Gate A00

P186 substitui a leitura anterior de que faltava apenas construir o gate de simulação: primeiro foi necessário corrigir o próprio setup, que produzia assinantes isolados por limite do gateway. O resultado relatado pelo autor em dois seeds indica que esse controle elimina aquela classe de falso resultado, mas a comparação main versus #6789 continua pendente. A hipótese de renovação permanece plausível, não confirmada por trace ou por teste diferencial. A PR não deve ser tratada como validada ponta a ponta, e o possível efeito sobre o scheduler saturado continua em aberto.

Sem mudança de nota, seleção ou adoção. Matriz N/D e Gate A00 PENDENTE. Nenhum teste, build, benchmark ou execução de software upstream foi realizado nesta revisão. Sem mudança de arquitetura no Ideal Mesh; ADRs e snapshots inalterados.

## Fontes fixadas

- [PR #6789 — comentários de status e configuração cap-30](https://github.com/freenet/freenet-core/pull/6789)
- [Issue #6808 — diagnóstico e controle da topologia isolada](https://github.com/freenet/freenet-core/issues/6808)
- [Issue #5564 — capacidade e telemetria de renovações](https://github.com/freenet/freenet-core/issues/5564)
- [Main Freenet observado `c5f6a27`](https://github.com/freenet/freenet-core/commit/c5f6a27ac3edb3d37284f4fe73795a2d46043dfc)
- [P184 — revisão estática do mecanismo de lease](A00-P184-FREENET-SUBSCRIPTION-LOCAL-HIT-RENEWAL-REVIEW-2026-12-12.md)
