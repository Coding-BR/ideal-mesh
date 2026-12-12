# A00 P87 — limpeza de TCP outbound após link-dead no FIPS

Data: 11/12/2026.

## Objetivo e escopo

Verificar se a remoção de um peer por timeout de liveness também fecha a conexão TCP de saída e se o reader dessa conexão possui deadline próprio. Revisão estática do FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`. Sem build, testes ou runtime.

Referências: [heartbeat e critério link-dead](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/mmp.rs#L479-L561), [rota de reap](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/mmp.rs#L612-L627), [ação do peer machine que remove o peer](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/peer_actions.rs#L521-L532), [remoção das tabelas locais](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/dispatch.rs#L114-L234), [reader criado para conexão TCP outbound sem deadline](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/tcp/mod.rs#L794-L808), [ramo `None` aguarda `read_fmp_packet` sem timeout e o reader só remove a conexão ao sair](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/tcp/mod.rs#L1142-L1245), [`connect_async` considera conectado qualquer endereço ainda presente no pool](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/tcp/mod.rs#L599-L609), [fechamento explícito remove do pool, aborta o reader e descarta o writer](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/tcp/mod.rs#L574-L590), [reconnect só é agendado para peer configurado com `auto_reconnect`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/peering/reconcile.rs#L918-L945), [timeout de handshake chama o fechamento do link](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/timeout.rs#L121-L168), [keepalive TCP default de 30s, configurável como zero para desativar](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/transport.rs#L356-L396) e [aplicação do keepalive no socket](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/tcp/mod.rs#L1312-L1318).

Referência complementar: [Disconnect autenticado remove o peer e agenda link-dead](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/dispatch.rs#L11-L102), [restart/replace inbound invalida o peer antigo pelo mesmo caminho](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/handshake.rs#L1061-L1094).

## Evidências

- O `check_link_heartbeats` considera um peer morto depois de `link_dead_timeout_secs` sem frame recebido; o default é 30 segundos. O reaper roteia `LinkDeadSuspected` ao peer machine. A ação `InvalidateSendState` remove o peer e chama `relink(..., None)`, que limpa a verificação do endereço.
- `remove_active_peer` remove o objeto peer, o `Link` e as entradas `addr_to_link`, além dos índices e estado de sessão. Esse caminho não chama `Transport::close_connection`. A limpeza de um transporte bootstrap sem uso é um caso à parte; o achado trata de instância TCP configurada e persistente.
- O TCP outbound inicia `tcp_receive_loop` com `deadline: None`. Nesse ramo, o reader aguarda `read_fmp_packet` diretamente. Enquanto o socket continua aberto sem entregar frame, não ocorre timeout de aplicação e a entrada outbound permanece no pool; o reader retira a entrada somente ao sair.
- `connect_async` retorna sucesso se ainda encontra uma conexão para o endereço no pool. Assim, eventual tentativa de re-peer para o mesmo endpoint pode considerar a conexão antiga conectada, em vez de iniciar outro TCP connect.
- `note_link_dead` só agenda retry para peer em `auto_connect_peers` cujo `auto_reconnect` esteja habilitado. Sem retry, não há um handshake pendente cujo timeout execute `cleanup_stale_connection`. O keepalive aplicado ao socket detecta falhas do caminho TCP segundo o SO; ele não prova que o processo FIPS remoto continua ativo se a pilha TCP remota ainda responde.
- Como comparação de lifecycle, o disconnect da API nativa remove o peer e depois chama `close_connection`; `cleanup_stale_connection` também fecha a conexão associada a handshake expirado.

- A mensagem autenticada `Disconnect` (tipo `0x50`) chama `handle_disconnect`, que remove o peer via `remove_active_peer` e agenda `note_link_dead`; o dispatcher limpa a verificação local, mas não chama `close_connection`. Se o peer remoto mantiver o TCP aberto após a mensagem, a conexão também fica sem dono no Node.
- `RestartThenPromote`/`ReplaceThenPromote` invalida o peer antigo pelo mesmo `InvalidateSendState` → `remove_active_peer`. Quando esse peer antigo usava TCP outbound e o socket segue aberto, a remoção do estado também não fecha a entrada antiga do pool.

## Resultado e alcance

**Há uma lacuna de fechamento de conexões TCP outbound após remoção do peer.** No link-dead, com peer que deixa de enviar frames mas mantém TCP aberto, o reaper remove seu estado do Node sem fechar socket nem abortar o reader; a conexão pode continuar ocupando FD, writer e entrada do pool além do timeout de link. Disconnect remoto e restart autenticado também removem o peer sem fechar explicitamente o transporte. O keepalive default configura o SO com tempo ocioso de 30 segundos, mas detecção depende do SO e não detecta uma aplicação silenciosa enquanto a pilha TCP remota responde; `keepalive_secs: 0` desativa esse mecanismo.

Se `auto_reconnect` estiver ativo, uma nova tentativa pode reutilizar a entrada antiga do pool. Se o handshake subsequente não completar, o reaper de handshake fecha o link; sem auto-reconnect, essa segunda limpeza não é garantida. O efeito é retenção de recurso e possível reuso de conexão obsoleta, não bypass de autenticação ou replay. O alcance de acumulação depende da quantidade de endpoints e do ciclo de conexão; não foi medido.

A conclusão se aplica a TCP configurado. Conexões TCP inbound recebem deadlines de primeiro frame/idle e fecham o reader quando expiram; UDP não mantém socket por peer. Não foram executados build, testes, fuzzing, benchmark ou runtime.

## Recomendação para eventual integração

No reap de liveness ou remoção de peer autenticado, fechar a conexão orientada associada ao `Link` antigo depois de obter `(transport_id, remote_addr)`, preservando qualquer conexão ainda carregada por outro peer no mesmo endereço. Adicionar verificação de lifecycle para confirmar que a entrada do pool some após link-dead e que um retry inicia conexão nova. Nenhuma alteração upstream foi feita nesta rodada.

Relacionado: [P66 — frames retidos por readers TCP sob saturação](A00-P66-FIPS-TCP-SENDER-RETENTION-REVIEW-2026-12-11.md), que cobre espera de `send().await` e deadline de leitura nas conexões inbound.