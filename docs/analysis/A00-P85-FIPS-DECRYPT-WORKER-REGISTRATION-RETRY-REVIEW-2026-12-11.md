# A00 P85 — retry de registro no decrypt worker FMP

Data: 11/12/2026.

## Objetivo e escopo

Verificar o comportamento quando a fila bounded do decrypt worker está cheia durante o registro de uma sessão FMP Unix, e se a sessão volta a tentar o offload nos pacotes seguintes. Leitura estática do FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; sem build, teste ou runtime.

Referências: [capacidade e criação da fila por shard](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/decrypt_worker.rs#L62-L62) e [bounded channel](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/decrypt_worker.rs#L226-L235), [registro retorna `false` sob fila cheia](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/decrypt_worker.rs#L301-L326), [flag de registro governa dispatch e fallback inline](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/encrypted.rs#L200-L272), [Node marca a sessão só quando registro entra na fila](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/encrypted.rs#L607-L634), [registro após promoção](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/peer_actions.rs#L254-L280), [ação genérica de registro é no-op](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/peer_actions.rs#L533-L546), [re-registro explícito no cutover FMP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/rekey.rs#L313-L328), [posse da janela P84](A00-P84-FIPS-REPLAY-WINDOW-LAYER-OWNERSHIP-REVIEW-2026-12-11.md).

## Evidências

- Cada shard recebe `WorkerMsg` por canal bounded de capacidade 32.768. `register_session` usa `try_send`; em `Full`, retorna `false` sem enfileirar o estado. O chamador só insere a chave em `decrypt_registered_sessions` quando recebe `true`.
- O caminho de receive despacha `Job` apenas se a chave está nesse conjunto. Caso contrário, continua pelo decrypt FMP inline na sessão Noise, com a mesma checagem de replay e autenticação. Depois do sucesso inline, esse caminho não chama `register_decrypt_worker_session`.
- O registro explícito ocorre durante promoção de conexão ou cutover/promoção de uma sessão nova. `PeerAction::RegisterDecryptSession`, que poderia parecer um retry genérico, é um no-op porque o registro foi movido para o executor de promoção.
- A mensagem de log da fila cheia diz “will retry on next packet”, e os comentários de `register_session` também descrevem retry posterior; a leitura estática dos call sites não encontrou essa nova tentativa por pacote para a mesma chave.

## Resultado e limites

Se a fila estiver cheia durante o registro, a sessão permanece no decrypt inline, em vez de ficar marcada como pertencente ao worker sem estado correspondente. Não identifiquei perda de autenticação ou quebra da replay window por essa condição; o efeito observado é a sessão não usar o offload e continuar consumindo o RX loop. A sessão só pode voltar a tentar por outro evento explícito de registro, como um cutover posterior. Frequência, duração e impacto de desempenho não foram medidos.

O follow-up de implementação pode decidir se vale adicionar nova tentativa limitada em evento posterior, preservando a transferência única do estado. Não foi alterado o upstream FIPS nem executado build, teste ou runtime. A00 segue pendente.
