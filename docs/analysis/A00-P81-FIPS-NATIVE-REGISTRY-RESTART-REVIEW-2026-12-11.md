# A00 P81 — persistência do registry da API nativa entre stop/start FIPS

Data: 11/12/2026.

## Objetivo, escopo e aceite

Verificar se `Node::stop`/`finish_shutdown` limpa o registry de flows e listeners nativos antes que o mesmo objeto `Node` possa ser iniciado novamente. Revisão estática do FIPS v0.5.3, commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`. **Interfaces afetadas:** `NodeState::can_start`, `Node::start`, `Node::native`, teardown e `native::registry::Registry`. Critérios: confirmar se Stopped permite restart, onde o registry é criado/resetado e como entradas antigas afetam portas e entrega. Sem build, testes ou runtime.

Referências: [Stopped permanece elegível para start](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/mod.rs#L203-L222), [Node::start cria novos canais mas não recria o registry](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/lifecycle/mod.rs#L1709-L1735), [campo `native` e criação nos construtores](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/mod.rs#L620-L630), [stop/finish_shutdown](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/lifecycle/mod.rs#L2413-L2450), [registry preserva ocupação de port/listener e valida `PortTaken`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/registry.rs#L324-L380), [entrega procura flows pelo registry](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/native/registry.rs#L447-L480).

## Evidências

- `NodeState::can_start()` retorna verdadeiro para `Created` e `Stopped`; `Node::start()` aceita esse estado e cria novamente os canais de transporte/RX.
- `Node` mantém `native: Registry` como campo. A busca encontrou a construção nos construtores, mas nenhuma atribuição/reset em `start`, `stop`, `finish_shutdown` ou no teardown. O `Registry` não oferece operação geral de limpeza; só há release por flow/listener e expiração de pendentes.
- `Registry::listen` e `Registry::connect` recusam uma porta que já existe em `ports`. Um listener ou flow ainda registrado ao parar o objeto continua reservando essa porta quando o mesmo objeto é iniciado novamente.
- `Registry::deliver` consulta as entradas estabelecidas por `FlowKey`; portanto, um registro antigo continua sendo candidato de entrega após restart se a mesma chave voltar a aparecer. Se os canais/tasks antigos já fecharam ou se um cliente antigo ainda recebe bytes depende da vida dos senders e FDs, não confirmada neste escopo.
- O teardown percorrido não envia `NativeMessage::Release` para todas as entradas e não substitui o registry. P80 registrou, em separado, o accept loop detached; limpar somente o socket não corrige o estado em memória do objeto `Node`.

## Resultado e limites

Há persistência estática de estado nativo entre ciclos de `stop` e `start` no mesmo objeto. Se a API estiver habilitada e havia flows/listeners no momento do stop, a reentrada pode herdar portas ocupadas e flows antigos; a consequência mais direta é falha `PortTaken`. Um possível roteamento para sink antigo é condicional à sobrevivência das tasks e descritores, não demonstrado. O default da API é off; não é um risco remoto.

Uma implementação integrada deveria liberar/resetar o registry e encerrar os recursos associados antes de publicar `Stopped`, e então iniciar com estado vazio. Sem execução ou reprodução; A00 permanece pendente.
