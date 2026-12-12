# A00 P80 — lifecycle da API nativa durante shutdown do nó FIPS

Data: 11/12/2026.

## Objetivo, escopo e aceite

Seguir a propriedade do listener da API nativa entre o início e o fim de `run_rx_loop_with_shutdown`, verificando se `Node::finish_shutdown` encerra o socket e as tasks que o servem. Revisão estática do FIPS v0.5.3, commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`. **Interfaces afetadas:** startup do RX loop, `NativeApi::accept_loop`, `Drop` do listener, `Node::finish_shutdown` e remoção de socket stale. Critérios: confirmar dono do `JoinHandle`, sinal de cancelamento e efeito de um novo bind no mesmo processo/runtime. Sem build, testes ou runtime.

Referências: [bind e `tokio::spawn` sem guardar o handle no RX loop](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/rx_loop.rs#L154-L174), [accept loop sem ramo de shutdown](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/mod.rs#L189-L224), [cleanup do caminho depende de `Drop`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/mod.rs#L227-L230), [finalização de Node segue o teardown do supervisor](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/lifecycle/mod.rs#L2709-L2730), [bind recusa socket que ainda está ouvindo](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/utils/sockbind.rs#L147-L160).

## Evidências

- Quando `node.native_api.enabled` está ligado, o RX loop faz bind síncrono e move o `NativeApi` para `tokio::spawn(socket.accept_loop(...))`; o `JoinHandle` retornado não é guardado. A busca no código encontrou essa única chamada de `NativeApi::accept_loop`.
- O `accept_loop` é um `loop` em torno de `listener.accept().await`. Não recebe token/future de cancelamento e não monitora o canal do Node; cada cliente também é criado com outro `tokio::spawn` desacoplado.
- O `NativeApi` remove o caminho IPC apenas em `Drop`. Como o loop detached mantém `self` e o listener vivo, o retorno do RX loop ou de `Node::finish_shutdown` não executa esse cleanup enquanto o runtime Tokio do host continua ativo.
- O receptor `native_rx` pertence ao frame do RX loop e fecha quando esse frame retorna. As tasks restantes mantêm seus `Sender`; comandos que dependem do receptor fechado não retomam o processamento do Node, mas o listener continua aceitando conexões.
- `sockbind::remove_stale_socket` testa se ainda há servidor conectado e devolve `AddrInUse` quando a conexão é aceita. Assim, um novo Node no mesmo processo/runtime e caminho pode não conseguir reabrir a API enquanto a task antiga persiste.
- A API é desativada por padrão. Em um daemon que encerra o processo/runtime por completo, o runtime encerra as tasks; o caso desta revisão é `Node::stop`/`finish_shutdown` embutido em um host que mantém o runtime vivo.

## Resultado e limites

Com a API habilitada, identifiquei uma lacuna de supervisão: o listener é lançado como task detached e não acompanha o ciclo de vida do Node. Se o RX loop terminar sem o runtime terminar, o socket pode permanecer aberto e ocupado, enquanto o servidor já perdeu o receptor de comandos. Isso pode deixar uma API aparentemente ativa, reter recursos e impedir reinicialização no mesmo socket path. O listener não deve ser tratado como remoto; depende de API opt-in e de shutdown/restart dentro de runtime ainda ativo.

O caminho rastreado não guarda um handle para cancelar/aguardar o accept loop. Uma integração deveria associar o listener ao supervisor do Node, sinalizar cancelamento antes do teardown e aguardar sua saída; para drenagem completa, também precisa coordenar as tasks de conexão que o accept loop cria. Sem reprodução dinâmica; A00 permanece pendente.
