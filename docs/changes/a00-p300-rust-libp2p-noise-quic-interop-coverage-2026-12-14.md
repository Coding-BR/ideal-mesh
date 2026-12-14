# Registro de mudança — cobertura Noise+QUIC do rust-libp2p v0.57.1 (P300)

- **Data:** 14/12/2026.
- **Objetivo:** esclarecer a cobertura efetiva do perfil P25 e separar a CI da suíte de interoperabilidade upstream.
- **Escopo/interfaces:** leitura estática de `ci.yml`, `interop-test.yml`, manifests e harnesses do SHA `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`; refina P292-LIB-03. Nenhum código ou workflow foi alterado.
- **Resultado:** o CI declarado não testa/builda o conjunto exato sem defaults `noise,quic`; o harness interop compila recursos adicionais e delega os pares ao `test-plans@master`. A variante QUIC usa a segurança própria do transporte; Noise é montado sobre TCP/WebSocket, não sobre QUIC. O workflow não roda em PRs de fork.
- **Verificação:** inspeção da árvore e fontes fixadas; nenhuma ação, build, teste, peer ou conexão foi executado.
- **Limites:** YAML descreve cobertura planejada, não resultado de execução; o código `@master` da ação externa e a matriz histórica do run são móveis/ausentes no pin. Não seleciona transport para o Ideal Mesh. Matriz N/D; Gate A00 PENDENTE.
