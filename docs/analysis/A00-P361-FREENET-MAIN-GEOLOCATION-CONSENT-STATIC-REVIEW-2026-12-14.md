# A00 P361 — revisão estática do consentimento de geolocalização no Freenet `main`

Data: 14/12/2026. Escopo: leitura dos arquivos no SHA [`8b109141a58928089ae87b7d12d454b48278865b`](https://github.com/freenet/freenet-core/commit/8b109141a58928089ae87b7d12d454b48278865b), ponteiro móvel `main` registrado em P360. Revisão documental; nenhum branch foi executado, compilado ou testado.

## Objetivo e aceite

Determinar se o novo acesso de web apps à geolocalização passa por consentimento do usuário, como a permissão pode ser revogada e quais limites permanecem. O resultado deve ficar separado do pin de release Freenet `v0.2.177` e não alterar notas ou seleção A00.

## Fluxo observado

- O commit adiciona uma shim para a API padrão `navigator.geolocation` em apps dentro de iframe sandboxed. Ela encaminha pedidos ao shell pai por `postMessage`; o próprio arquivo declara que não é uma fronteira de segurança, pois qualquer script do iframe pode emitir as mesmas mensagens. A decisão fica no broker do shell. [Shim](https://github.com/freenet/freenet-core/blob/8b109141a58928089ae87b7d12d454b48278865b/crates/core/src/server/path_handlers/assets/geolocation_shim.js#L769-L796).
- O broker usa a identidade de caminho do app para associar a permissão a esse app. Sem concessão existente, a decisão não é conceder silenciosamente: abre o prompt do shell. Um “allow once” vale na sessão/página; a concessão persistente “always” não é oferecida em modo hosted. A API real do navegador continua sendo chamada, portanto o consentimento do shell não substitui o bloqueio/permissão do navegador e do sistema operacional. [Commit e arquivos alterados](https://github.com/freenet/freenet-core/commit/8b109141a58928089ae87b7d12d454b48278865b) · [Broker do shell](https://github.com/freenet/freenet-core/blob/8b109141a58928089ae87b7d12d454b48278865b/crates/core/src/server/path_handlers/assets/shell_bridge.js).
- A página de permissões documenta que a lista de concessões permanentes e recusas recentes é mantida no `localStorage` do navegador. Revogar remove a chave; eventos de armazenamento fazem abas abertas interromper o uso e exigem novo pedido na próxima tentativa. [Gerenciador de permissões](https://github.com/freenet/freenet-core/blob/8b109141a58928089ae87b7d12d454b48278865b/crates/core/src/server/client_api/permission_prompts/assets/apps_permissions.html#L1322-L1337) · [Revogação e armazenamento](https://github.com/freenet/freenet-core/blob/8b109141a58928089ae87b7d12d454b48278865b/crates/core/src/server/client_api/permission_prompts/assets/apps_permissions.html#L1707-L1726).
- O commit também modifica a ponte e adiciona testes de fonte para o broker. A existência desses testes não foi tratada como resultado de execução. [Arquivo de testes](https://github.com/freenet/freenet-core/blob/8b109141a58928089ae87b7d12d454b48278865b/crates/core/src/server/shell_bridge_geolocation.test.mjs).

## Impacto e limites

O gate no shell oferece uma decisão por app e uma rota de revogação local, reduzindo concessões silenciosas na API mediada. A shim isoladamente não protege contra mensagens forjadas pelo próprio app; essa responsabilidade é do broker. Depois que a API entrega coordenadas ao app, este código não controla o que o app faz com elas ou se tenta transmiti-las a terceiros. Portanto, o prompt expressa consentimento para acesso à localização, não uma garantia sobre uso posterior dos dados.

Esse achado aplica-se ao Freenet `main` no SHA acima. P360 confirmou que o pin estável mais recente consultado continua `v0.2.177` no SHA `725d894a545d5c80abed12f53253413d800f336f`; não se infere que o release contenha essa mudança. O workspace Ideal Mesh não incorpora esse runtime, então não há efeito direto demonstrado no comportamento atual do projeto.

## Decisão e pendências

Sem mudança de nota, requisitos, arquitetura ou seleção. Se o branch móvel for considerado em comparação futura, manter geolocalização como superfície sensível e verificar no release/pin efetivamente escolhido o fluxo completo, comportamento hosted/local, integração com permissões do navegador e testes próprios. Revisão de segurança abrangente e P35 continuam pendentes; Gate A00 permanece pendente.

## Referências locais

- [P360 — rebaseline dos pins e branches](A00-P360-UPSTREAM-REFERENCE-REBASELINE-2026-12-14.md).
- [Ficha Freenet](../audit/FICHA-FREENET.md).
