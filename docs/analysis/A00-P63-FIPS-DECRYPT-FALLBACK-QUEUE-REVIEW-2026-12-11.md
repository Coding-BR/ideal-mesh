# A00 P63 — fila de retorno do worker de decrypt FIPS sem limite

Data: 11/12/2026.

## Objetivo, escopo e aceite

Objetivo: seguir os resultados do worker de decrypt até o consumidor no `rx_loop` e verificar se a fila de retorno tem limite de mensagens/bytes ou backpressure, apesar da fila de entrada limitada do worker.

Escopo: leitura estática do FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; canal de fallback, despacho FMP para worker, envio dos resultados, consumo no `rx_loop` e condição de inicialização Unix. Referências: [campo e criação do canal unbounded](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/mod.rs#L828-L840) e [instanciação](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/mod.rs#L950-L955), [despacho da sessão estabelecida ao worker](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/encrypted.rs#L199-L235), [capacidade da fila de entrada e descarte quando cheia](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/decrypt_worker.rs#L62-L63) e [criação/dispatch](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/decrypt_worker.rs#L228-L279), [AEAD e envio do buffer de retorno](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/decrypt_worker.rs#L385-L528), [processamento de cada fallback](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/encrypted.rs#L515-L570), [drenagem pelo `rx_loop`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/rx_loop.rs#L220-L320), [ativação padrão dos workers Unix](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/lifecycle/mod.rs#L1753-L1775) e [semântica de `unbounded_channel`](https://docs.rs/tokio/latest/tokio/sync/mpsc/fn.unbounded_channel.html). Não foram executados build, testes ou runtime.

Aceite: determinar se a capacidade `32768` de cada fila de entrada do worker limita também o número ou bytes de buffers já descriptografados aguardando o `rx_loop`.

## Evidências

| Fronteira | Evidência | Conclusão limitada |
|---|---|---|
| Canal de retorno | `Node` guarda `UnboundedSender`/`UnboundedReceiver<DecryptWorkerEvent>` e cria o par com `tokio::sync::mpsc::unbounded_channel`. A documentação Tokio define que não há backpressure e que mensagens podem ficar armazenadas arbitrariamente se o receiver atrasar. | O canal de saída do pool não tem capacidade máxima nem limite por bytes. |
| Dados retidos | Cada `Plaintext(DecryptFallback)` contém `packet_data: Vec<u8>`. Depois de abrir a AEAD FMP in-place e aceitar o contador na replay window, o worker move esse mesmo vetor para o evento e chama `fallback_tx.send(...)`. | Cada mensagem pendente pode manter um buffer de frame completo alocado; a fila pode reter memória proporcional ao total de buffers aguardando. |
| Fila de entrada do worker | A entrada de cada shard é `crossbeam_channel::bounded(32768)`; `dispatch_job` usa `try_send` e descarta o job se a fila estiver cheia. | Existe limite de contagem na direção rx_loop→worker, mas não limita a fila separada worker→rx_loop. O limite de entrada não fornece backpressure de ponta a ponta. |
| Caminho de produção | Em Unix, depois que a sessão FMP está registrada, `handle_encrypted_frame` envia o `DecryptJob` ao worker e retorna. O worker emite um evento `Plaintext` para cada frame que autentica; os comentários e o caminho atual devolvem todos os link messages ao `rx_loop` para dispatch normal. | Tráfego válido de uma sessão FMP autenticada pode alimentar o canal de retorno mesmo sem o conteúdo interno passar validação FSP/serviço. |
| Caminho consumidor | Um único `rx_loop` recebe os eventos e chama sequencialmente `process_decrypt_worker_event`/`process_decrypt_fallback`; o loop drena lotes de até 256 eventos e também atende pacotes recebidos, tick e outras ações. | O lote limita trabalho por rodada, não o tamanho total da fila. O canal não bloqueia produtores quando o RX processa eventos mais devagar. |
| Ativação | Em Unix, `FIPS_DECRYPT_WORKERS` define a quantidade; sem variável, o default é `available_parallelism()`. `FIPS_DECRYPT_WORKERS=0` desativa o pool e usa o caminho inline. Em não-Unix, esse pool não é criado. | A condição aplica-se ao worker ativo em Unix; não se aplica ao caminho inline ou à configuração sem workers. |

## Resultado e classificação

**O limite de 32768 mensagens por fila de entrada não limita o canal de retorno do worker.** No perfil Unix com decrypt workers ativos, cada resultado autenticado move um `Vec<u8>` para um canal Tokio sem capacidade finita. Se os workers produzirem resultados mais rápido do que o `rx_loop` consegue processá-los por tempo suficiente, o processo poderá reter buffers sem backpressure nessa fronteira e sofrer pressão de memória.

A retenção dos buffers grandes (`Vec<u8>` de frames plaintext) exige tráfego FMP autenticado e workers ativos. Porém, o mesmo `unbounded_channel` também recebe `DecryptFailure` após falha de AEAD: frames não autenticados podem chegar a essa publicação após o lookup de receiver index, sob as precondições rastreadas em [P86](A00-P86-FIPS-DECRYPT-FAILURE-QUEUE-PREAUTH-REVIEW-2026-12-11.md). Assim, a fila de eventos não é alimentada exclusivamente por conteúdo autenticado; os relatórios de falha são pequenos, e crescimento/memória/impacto não foram reproduzidos nem medidos. Não foi atribuída severidade CVSS.

Este é um ponto de fila distinto de P59: P59 trata `TunTx` mesh→TUN; P63 trata o canal intermediário worker→`rx_loop`, anterior ao dispatch FSP. P62 avaliou MMP/ECN e rate limits, mas não cobre esta fronteira. Para integração do Ideal Mesh, cada fila que retenha pacotes deve ter orçamento em bytes e política explícita sob saturação, inclusive entre tarefas concorrentes.

## Limites e decisão

- Revisão estática somente no commit FIPS indicado; nenhuma alteração upstream.
- Não foram executados build, testes, fuzzing, benchmark ou runtime.
- A consequência depende do balanço de produção/consumo em runtime; apenas a ausência de backpressure e de capacidade no canal estático foi confirmada.
- A fila anterior transport→Node é bounded por contagem, mas sua capacidade e validação local estão detalhadas em [P64](A00-P64-FIPS-TRANSPORT-INGRESS-QUEUE-REVIEW-2026-12-11.md); isso não dá capacidade finita ao canal de fallback aqui analisado.
- Sem mudança de arquitetura: ADRs, snapshots e topologia mantidos.
