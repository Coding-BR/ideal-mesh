# A00 P76 — limites de recursos da API nativa no FIPS

Data: 11/12/2026.

## Objetivo, escopo e aceite

Revisar se os limites configuráveis da API nativa têm tetos compatíveis com as alocações que governam. Análise estática do FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; Tokio 1.53.1 conforme lockfile. **Interfaces afetadas:** `NativeApiConfig.backlog`, `max_flows`, validação da configuração, `Connection::listen`, registry e canais Tokio. **Critérios de aceite:** rastrear os valores da configuração até buffers/canais e o comportamento de capacidade excessiva; separar defaults do caso de configuração extrema. Sem build, testes ou runtime.

Referências FIPS: [campos e defaults da API nativa](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/node.rs#L964-L1062), [validação de `backlog` e `pending_per_flow`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/mod.rs#L1827-L1858), [limites copiados ao registry](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/mod.rs#L165-L180), [buffer e canal criados por `listen`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/mod.rs#L580-L628), [task por conexão local](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/mod.rs#L189-L215), [admissão limitada por `max_flows`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/registry.rs#L360-L380) e [`mpsc::channel` do Tokio 1.53.1 faz panic se a capacidade exceder `MAX_PERMITS`](https://github.com/tokio-rs/tokio/blob/tokio-1.53.1/tokio/src/sync/mpsc/bounded.rs#L120-L162).

## Evidências

- A configuração limita `pending_per_flow` a 64 e exige que seja pelo menos 1. `backlog` só tem validação mínima de 1; não há teto configurado para `backlog` nem para `max_flows`. Os defaults são 16 para `backlog`, 16 para `pending_per_flow` e 256 para `max_flows`.
- `NativeApi::bind` copia `backlog` e `max_flows` para os limites do registry sem normalizar ou impor outro teto.
- Ao receber um comando local `listen`, `Connection::listen` usa `backlog` diretamente como capacidade do canal Tokio de arrivals e calcula `budget = queue * ARRIVAL_ALLOWANCE` para os buffers dos sockets. Se as chamadas de `set_sndbuf`/`set_rcvbuf` falham, o código apenas registra aviso e continua até criar o canal.
- A versão Tokio fixada documenta que `mpsc::channel` faz panic para capacidade maior que `Semaphore::MAX_PERMITS`. O comando `listen` roda dentro de uma task separada por conexão local; portanto um valor extremo pode encerrar essa task/conexão na criação do canal. A multiplicação do orçamento não usa `checked_mul`: pode panicar em perfis que verificam overflow ou transbordar silenciosamente nos que não verificam, antes de chegar ao canal.
- `max_flows` é um limite de contagem, não um orçamento de memória. Um valor muito alto permite que o registry admita mais flows, cada qual com estado, tarefas, canais e socket pairs. Não há análise estática que transforme esse valor em teto agregado de memória.

## Resultado e limites

Existe uma lacuna de validação para configurações extremas da API nativa: a multiplicação não checada pode panicar em perfis com overflow checks ou transbordar silenciosamente nos demais; se o cálculo prosseguir, um `backlog` acima da capacidade aceita pelo Tokio pode fazer panic no canal de `listen`. Valores muito altos também podem solicitar buffers/canais incompatíveis com os recursos do host. Um `max_flows` muito alto deixa o teto real dependente de memória e descritores. Isso não afeta os defaults observados e não é um caminho remoto sem outras condições: a API está desligada por padrão, exige acesso local ao socket e o ingresso de um flow depende de uma sessão autenticada.

Não foi medido o limiar efetivo de alocação nem reproduzido panic ou exaustão. Para uma integração própria, impor tetos explícitos a `backlog` e `max_flows`, validar o orçamento agregado com aritmética checked antes de iniciar o listener e recusar configuração acima das capacidades do canal/host em vez de deixar o comando falhar durante o uso. P76 não altera protocolo ou arquitetura e não aprova a API nativa; A00 permanece pendente.
