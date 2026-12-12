# A00 P78 — admissão e duração de conexões da API nativa FIPS

Data: 11/12/2026.

## Objetivo, escopo e aceite

Verificar quantas sessões locais da API nativa o daemon admite, quanto tempo uma sessão pode permanecer aberta e se os limites de `backlog`/`max_flows` também limitam clientes ociosos. Revisão estática do FIPS v0.5.3, commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`. **Interfaces afetadas:** `NativeApi::accept_loop`, `Connection::run`, `read_command` e `NativeApiConfig`. Critérios: seguir o aceite até o handler, distinguir sessões de API de flows e identificar timeout/limite de concorrência. Sem build, testes ou runtime.

Referências: [accept e criação de uma task por conexão](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/mod.rs#L189-L218), [loop de comandos até EOF e leitura sem deadline](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/mod.rs#L1336-L1357), [leitor com limite de 8 KiB, sem timeout próprio](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/mod.rs#L1366-L1412), [backlog e max_flows descritos como cotas de flows](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/node.rs#L995-L1008), [API desligada por padrão](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/node.rs#L964-L973), [política Unix de owner/grupo e modo do socket](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/utils/sockbind.rs#L20-L61).

## Evidências

- O `accept_loop` aceita cada socket e chama `tokio::spawn` para `serve`. Nesse caminho não há contador, `Semaphore` ou cota de sessões ativas.
- `Connection::run` processa comandos em sequência e continua até EOF ou erro. Antes do primeiro comando, durante uma linha parcial ou entre comandos, `read_command` aguarda novos bytes sem `tokio::time::timeout` ou deadline equivalente.
- `MAX_COMMAND = 8192` limita a memória da linha; não encerra uma conexão ociosa que ainda não atingiu o limite. O cliente pode não enviar bytes ou deixar aberta uma linha parcial menor que o teto.
- `backlog` limita flows pendentes por listener e `max_flows` limita flows no registry. Os nomes/caminhos de validação não limitam as sessões IPC que ainda não criaram flow.
- A API está desativada por padrão. No Unix, o bind aplica modo `0770` e grupo `fips` (ou owner quando esse grupo não existe); portanto, a origem relevante é um processo local que pode abrir o socket, não um peer remoto da malha.

## Resultado e limites

Não encontrei limite de concorrência nem inatividade no servidor de sessões da API dentro do caminho revisado. Com a API habilitada, um usuário local autorizado pode manter várias conexões abertas, inclusive sem enviar comando, e cada uma conserva socket e task até EOF/erro. O consumo prático continua sujeito aos limites de descritores, memória e escalonamento do host; a análise não quantifica impacto em runtime. Isto é uma condição local de disponibilidade, não uma exposição remota demonstrada, e depende da API estar explicitamente habilitada e do acesso local ao socket.

`backlog`/`max_flows` não mitigam esse caso porque medem flows, enquanto sessões ociosas ainda não ocupam esses slots. Para integração própria, avaliar um teto explícito de sessões simultâneas e deadline de inatividade/leitura, preservando a política de socket local. Não houve exploração nem alteração upstream; A00 permanece pendente.
