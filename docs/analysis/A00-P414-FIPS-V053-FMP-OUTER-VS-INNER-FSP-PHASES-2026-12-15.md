# A00 P414 — distinguir fases externas FMP e internas FSP

Data: 15/12/2026. Revisão estática do pin FIPS v0.5.3 `f4a5b4a8e61e340e6be7551608109a5c399f8353`, motivada pela precisão de camada no roteiro P413. Nenhum teste, build ou tráfego foi executado.

## Objetivo, escopo e aceite

**Objetivo:** tornar explícito que `PHASE_MSG1` do FMP e `FSP_PHASE_MSG1` do FSP pertencem a dispatchers diferentes, para que o observador P405 não seja confundido com a preparação de sessão necessária a P412.

**Escopo:** caminho de envio da sessão FSP, encapsulamento na ligação FMP, dispatch externo do harness e parsing interno FSP.

**Risco:** ler “frames `PHASE_ESTABLISHED`, não `PHASE_MSG1`” como se o protocolo FSP não tivesse seu próprio handshake. Isso apagaria a preparação FSP da fixture ou atribuiria suas fases ao limiter FMP.

**Interfaces afetadas:** documentação de análise e critérios da fixture. Nenhuma API, código, dependência, ADR, snapshot ou arquitetura muda.

**Aceite:** registrar que setup FSP continua obrigatório; seus `FSP_PHASE_MSG1/2/3` são carregados em `SessionDatagram` por uma ligação FMP estabelecida, enquanto o limiter P405 é chamado pelo handler externo FMP `PHASE_MSG1`.

## Evidência estática no pin

O dispatcher externo do harness lê o `CommonPrefix` FMP e encaminha `PHASE_MSG1` a `handle_msg1`, `PHASE_MSG2` a `handle_msg2` e `PHASE_ESTABLISHED` a `handle_encrypted_frame`. O limiter observado em P405 é iniciado dentro de `handle_msg1`; portanto, é uma decisão do handshake FMP externo.

Na preparação de sessão, `Node::initiate_session` cria `SessionSetup`, que contém a primeira mensagem do handshake Noise da sessão FSP, empacota a mensagem em `SessionDatagram` e chama `send_session_datagram`. Esse método codifica o datagrama e chama `send_encrypted_link_message` para o próximo peer FMP. O caminho de envio cifra o link e constrói o cabeçalho externo estabelecido.

No recebimento, o dispatch do link identifica o tipo `0x00` como `SessionDatagram`; `handle_session_payload` então lê o prefixo FSP interno e encaminha `FSP_PHASE_MSG1`, `FSP_PHASE_MSG2`, `FSP_PHASE_MSG3` e `FSP_PHASE_ESTABLISHED` aos handlers próprios do FSP. Assim, uma mensagem de setup FSP tem fase interna FSP, mas atravessa cada salto como conteúdo protegido de um frame FMP `PHASE_ESTABLISHED`.

Fontes no commit fixado: [dispatcher FMP do harness](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/spanning_tree.rs#L339-L380) · [entrada do limiter em `handle_msg1`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/handshake.rs#L605-L620) · [`initiate_session` cria e envia SessionSetup](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/session.rs#L2893-L2933) · [`send_session_datagram` usa o link cifrado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/session.rs#L3633-L3670) · [cifra do link e cabeçalho estabelecido FMP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/mod.rs#L3883-L4040) · [dispatch de SessionDatagram](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/dispatch.rs#L11-L35) · [dispatch das fases internas FSP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/session.rs#L430-L478) · [constantes das fases FSP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/proto/fsp/wire.rs#L48-L57).

## Consequência para P292-FIP-02

Manter a sequência P413: estabelecer os enlaces FMP, preparar uma sessão FSP por spoke, confirmar dados baseline nos dois sentidos, backdate dos dois `ActivePeer` por aresta e só então capturar o baseline do observador FMP e iniciar T0–T4. O setup FSP é indispensável aos witnesses de dados P412, mas seu handshake interno não consome o contador P405 de novos `PHASE_MSG1` externos do FMP. Capturar o baseline depois de todo o setup também protege a fixture contra tráfego de preparação incidental.

## Limites

Esta revisão reconcilia a terminologia e o caminho de dispatch por leitura do pin; não implementa nem executa a fixture multi-peer. P292-FIP-02, Gate A00 e P35 continuam pendentes. Nenhuma nota ou seleção de candidato muda.
