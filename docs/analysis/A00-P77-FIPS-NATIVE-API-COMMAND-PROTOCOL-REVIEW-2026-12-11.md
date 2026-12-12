# A00 P77 — protocolo de comandos da API nativa no FIPS

Data: 11/12/2026.

## Objetivo, escopo e aceite

Revisar o limite de entrada, parsing e despacho dos comandos da API nativa, incluindo a fronteira de `debug_commands`. Análise estática do FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`. **Interfaces afetadas:** leitor de linhas Unix, `serde_json::Request`, `native::protocol::parse`, comandos `connect/listen/stats/inject/arrive` e configuração da API. **Critérios de aceite:** seguir bytes até o tipo/handler, verificar limites e gate de depuração, separar a superfície disponível ao grupo local da trilha autenticada FSP. Sem build, testes ou runtime.

Referências FIPS: [leitor limitado a 8 KiB](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/mod.rs#L114-L122), [despacho e gate de debug](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/mod.rs#L455-L498), [comandos tipados e validação](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/protocol.rs#L180-L338), [handlers node-wide de `stats`, `inject` e `arrive`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/mod.rs#L665-L741), [leitura e rejeição de linha acima do limite](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/mod.rs#L1366-L1412), [API e comandos de debug desligados por padrão](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/node.rs#L964-L1064) e [bind Unix com política de grupo/modo](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/utils/sockbind.rs#L20-L61).

## Evidências

- `read_command` acumula uma linha até 8192 bytes e devolve `InvalidData` se o limite for excedido. O handler desserializa `Request`, converte parâmetros para structs com tipos definidos e devolve erro para JSON inválido ou formato incompatível.
- `connect` e `listen` validam portas de origem/destino contra as faixas reservadas; `connect` também decodifica o `npub` antes de registrar o flow. `inject.repeat` aceita de 1 a 64. A linha de comando impõe um teto total aos campos hexadecimais de `inject`/`arrive`.
- `answer()` verifica `debug_name()` antes de despachar `stats`, `inject` ou `arrive`; com a flag desligada, responde com recusa. A configuração define tanto a própria API quanto `debug_commands` como desativados por padrão.
- Quando ativados, os comandos de debug são deliberadamente node-wide: `stats` consulta o mapa compartilhado de flows, `inject` pode escrever em qualquer flow do nó e `arrive` aceita um peer declarado pelo cliente e executa a mesma entrega de um datagrama recebido. O código documenta essa autoridade e mantém o recurso fora dos pacotes de produção.
- A API não autentica cada processo por identidade de usuário. Seu acesso deriva da permissão local do socket Unix (grupo `fips`, modo `0770`, conforme P15); o gate de debug reduz comandos de harness, mas não substitui essa fronteira nem a autenticação das sessões FSP.

## Resultado e limites

Não identifiquei bypass do limite de linha, das validações de porta ou do gate de `debug_commands` no caminho estático revisado. O parser tem tamanho máximo e decisões tipadas antes de tocar no registry. P77 complementa P15, que deixou explícito que o protocolo da API nativa ainda não havia sido percorrido; esta leitura cobre o envelope e o despacho, não a configuração real de ACLs, o ciclo completo de um processo cliente ou a autenticação criptográfica da malha.

O risco de privilégio local permanece condicional e documentado: qualquer processo autorizado a abrir o socket pode atuar pela identidade do nó nos comandos normais; se `debug_commands` for habilitado, o acesso adicional a flows e entregas é node-wide. Não houve exploração ou execução. Para integração própria, manter ambos os defaults desativados até a política de usuários/serviços ser definida e não empacotar `debug_commands=true`. Sem alteração upstream ou arquitetural; A00 permanece pendente.
