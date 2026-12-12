# A00 P173 — backoff de ausências GET/SUBSCRIBE no Freenet

Data: 12/12/2026.

## Objetivo e escopo

Revisar em conjunto os PRs [#6807](https://github.com/freenet/freenet-core/pull/6807) e [#6817](https://github.com/freenet/freenet-core/pull/6817), incluídos no Freenet v0.2.177. O primeiro adicionou memória local para resultados NotFound; o segundo alterou o limiar de ativação após regressões nos retries de aplicações. A análise descreve o comportamento final, não o desenho intermediário de #6807.

A fonte estática foi fixada no commit `725d894a545d5c80abed12f53253413d800f336f`. A tag v0.2.177 não tem assinatura verificável no material já conferido nesta auditoria. Nenhum código, script, build ou teste do Freenet foi executado.

## Contexto informado pelos PRs

O PR #6807 relata um cliente na versão 0.2.175 que repetia buscas por uma chave nunca publicada: aproximadamente 30 mil pedidos SUBSCRIBE por hora distribuídos por 235 peers reportantes, com queda da taxa agregada de sucesso de aproximadamente 97% para 70%. São números do relato upstream, não uma medição reproduzida nesta revisão.

O primeiro desenho suprimia a chave depois de uma única ausência conclusiva por 30 s, com jitter. O PR #6817 registra efeitos sobre a escada de retries do River e uma consulta duplicada imediata do riverctl, então passou a exigir três ausências em dois minutos e reduziu a primeira janela para 10 s. O replay de incidente descrito em #6817 é simulado com tempo virtual; não é medição de produção.

## Comportamento observado na versão auditada

### Evidência e caminhos cobertos

A origem só registra ausência depois de uma busca elegível esgotada que enviou ao menos uma tentativa e em que todas as tentativas contam como NotFound para a chave pedida. Timeout, falha de envio, peer perdido ou resposta para outra chave tornam a busca inconclusiva. Em GET, o contador de tentativas pode avançar antes de um hop remoto ficar registrado, enquanto o NotFound só conta com hop remoto registrado. Cada busca inconclusiva coberta incrementa o contador correspondente e não cria strike.

O gate cobre GET de cliente, GET delegado e SUBSCRIBE iniciado por cliente/delegate nos caminhos WebSocket e delegate. Renovações, SUBSCRIBEs direcionados e GETs internos de repair, auto-fetch ou pinned não são gated nem alimentam o cache. SUBSCRIBE sem peer termina antes da busca e não é contado como inconclusivo.

### Ativação, janelas e limpeza

- As primeiras duas ausências conclusivas não suprimem pedidos. A terceira arma a chave se as três ocorrerem dentro de 120 s; o intervalo desliza quando as três não cabem nessa janela.
- A primeira janela é 10 s com jitter de ±20% (8–12 s). Novas ausências conclusivas após o término da janela dobram a duração, até o teto de 240 s. Ausências de buscas já em andamento durante uma janela não aumentam strikes nem estendem seu término, embora atualizem o instante da última ausência.
- Uma chave armada só volta ao estado inicial depois de 480 s sem nova ausência. Um loop com intervalo superior a cerca de 60 s entre as ocorrências não chega a armar.
- A entrada é removida quando o store local confirma que a cópia existe ou quando GET, SUBSCRIBE ou PUT conclui com sucesso. O gate consulta o store antes de suprimir, falha aberto se o store não responde e consulta de novo depois para lidar com sucesso/PUT concorrente.
- O cache é por nó e chave, não por cliente; é mantido em memória no Ring e desaparece ao reiniciar o nó. Uma PUT em outro nó não invalida a entrada imediatamente: uma chave ausente localmente pode receber resposta NotFound até o fim da janela, limitada a 240 s desde a última ausência.

### Concorrência e efeito para aplicações

SUBSCRIBEs concorrentes da mesma chave compartilham uma caminhada de rede: um líder pesquisa, e cada follower guarda uma marca de sequência quando entra. Se uma ausência conclusiva é registrada depois da marca e o store local segue ausente, o follower compartilha a resposta do líder mesmo que o backoff ainda não esteja armado. O teste-fonte correspondente modela cinco SUBSCRIBEs simultâneos custando uma caminhada. Se o líder não registra conclusão, os followers caminham em paralelo após a espera limitada; isso é intencional. GET não usa esse mecanismo de coalescimento.

O limiar de três ocorrências deixa passar os quatro primeiros GETs da escada River testada. Mesmo assim, o estado é compartilhado por chave entre apps e execuções locais: ocorrências anteriores podem já ter fornecido os dois primeiros strikes. O teste de jitter do PR indica que um GET posterior da escada pode ser suprimido em parte dos cenários. A duplicata imediata do riverctl após apenas uma ausência chega à rede, mas uma chave previamente armada ainda pode suprimi-la. O ajuste reduz, mas não elimina, o risco de atraso ou de uso de geração antiga descrito pelo PR #6817.

### Telemetria, logs e limites

- Um GET de cliente suprimido retorna NotFound localmente e sai antes do resultado terminal/op-stats normal. O router snapshot tem contadores para pedidos suprimidos e buscas inconclusivas. O schema do snapshot local recebeu campos aditivos com default Serde; a fonte revisada não altera wire protocol nem freenet-stdlib.
- O caminho de GET cliente emite um `tracing::info!` para cada supressão, incluindo transaction ID, `instance_id` e tempo restante. Não há rate limit por chave visível nesse call site. Assim, o tráfego remoto pode cair enquanto o volume de logs locais continua acompanhando as requisições; o ID da chave também permanece nos logs.
- A resposta NotFound no wire não distingue chave inexistente de recusa por overload/admission no relay. Exigir NotFound em todas as tentativas torna falsa ativação por overload menos provável, mas não impossível.
- O teto declarado de 4.096 entradas não é admissionado atomicamente. A sequência `contains_key`/`len` seguida de inserção por `entry` permite que inserções concorrentes de chaves distintas observem espaço disponível e ultrapassem transitoriamente o teto. O teste-fonte `the_map_never_exceeds_its_bound_and_evicts_the_soonest_ending` preenche o mapa sequencialmente e não cobre essa corrida. A magnitude e duração de eventual excedente não foram medidas; registrar como condição estática para validar, não como exploração demonstrada. Quando o mapa já é observado cheio, a rotina remove entradas esquecíveis e depois as de janela mais próxima em lotes de 512, podendo descartar progresso de arming ou entradas ainda ativas.
- O backoff é apenas no originador. Relays e findabilidade de PUT não mudam, mas o efeito local de NotFound atravessa apps que compartilham o mesmo nó.

## Declarações upstream e verificação deste trabalho

Foram lidos seletivamente o módulo de backoff, os gates dos drivers GET/SUBSCRIBE e testes-fonte de arming, jitter, escada River, duplicata imediata, concorrência de SUBSCRIBE, evidência inconclusiva e capacidade do mapa. O PR #6817 declara `cargo fmt --check`, clippy, 11.558 testes de biblioteca aprovados e 275 testes de integração de simulação aprovados; não foram executados nesta auditoria. O teste de capacidade citado acima é sequencial. Não houve benchmark, reprodução de tráfego nem validação de logs em deployment.

Fontes fixadas:

- [módulo de backoff](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/operations/not_found_backoff.rs)
- [driver GET](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/operations/get/op_ctx_task.rs)
- [driver SUBSCRIBE](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/operations/subscribe/op_ctx_task.rs)
- [PR #6807](https://github.com/freenet/freenet-core/pull/6807) e [PR #6817](https://github.com/freenet/freenet-core/pull/6817)

## Resultado para o Gate A00

A revisão não escolhe dependência nem autoriza importação de código. Nenhuma nota muda; a matriz permanece N/D e o Gate A00 continua PENDENTE. Não há mudança de arquitetura no Ideal Mesh; ADRs e snapshots permanecem inalterados.
