# A00 P413 — setup FSP necessário aos witnesses de tráfego multi-peer

Data: 15/12/2026. Revisão estática do pin FIPS v0.5.3 `f4a5b4a8e61e340e6be7551608109a5c399f8353` para validar a pré-condição dos witnesses P412. Nenhum teste, build ou tráfego foi executado.

## Objetivo, escopo e aceite

**Objetivo:** confirmar que a fixture hub-spoke do P292-FIP-02 consegue estabelecer as sessões FSP exigidas para os testes de dados pós-cutover e registrar uma ordem que preserve a idade do enlace FMP.

**Escopo:** construção da topologia FMP, caches de coordenadas, criação de sessão FSP, entrega manual dos pacotes e controles de dados baseline existentes.

**Riscos:** supor que a convergência da árvore cria FSP; iniciar a prova de pós-cutover sem sessão de dados; ou backdate das idades FMP antes de fazer setup e acabar invalidando o requisito temporal de responder.

**Interfaces afetadas:** critério e documentação de auditoria apenas. Nenhuma API, código, dependência, ADR, snapshot ou arquitetura muda.

**Aceite:** fixar a ordem: convergir FMP, popular caches, abrir uma sessão FSP por spoke e confirmar dados baseline em ambos os sentidos; só então backdate os ActivePeer dos seis lados para o requisito P401 e iniciar os rekeys.

## Evidência do harness e dos testes

`run_tree_test_with_configs` constrói os `TestNode`s e chama `converge_nodes`, que inicia `initiate_handshake` em cada aresta e verifica peers FMP bidirecionais. Isso não chama `Node::initiate_session` e, por si, não cria uma sessão end-to-end FSP. O cache de coordenadas também é preenchido por um helper separado, `populate_all_coord_caches`.

O teste `test_tun_outbound_established_session` explicita a sequência ausente: após o peering FMP, preencher caches, chamar `Node::initiate_session` com endereço e chave do destino, processar os pacotes, e verificar que o estado da sessão ficou established antes de enviar IPv6 para o TUN receiver.

O padrão mais próximo é `aged_link_pair`: estabelece FMP e FSP, confirma sessões estabelecidas nos dois nós, instala canais TUN, envia um payload em cada sentido e verifica exatamente os bytes recebidos; somente depois backdate o registro ActivePeer nos dois lados. É a ordem recomendada para cada hub-spoke da fixture P292. O dispatcher do harness processa frames `PHASE_ESTABLISHED` com `handle_encrypted_frame`, em passes manuais; não há chamada automática de `check_rekey` ou `run_rx_loop` (P403). [topologia FMP configurada](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/spanning_tree.rs#L836-L884) · [cache de coordenadas](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/spanning_tree.rs#L886-L912) · [teste de setup FSP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/session.rs#L1014-L1085) · [par com baseline bidirecional antes do backdate](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/session.rs#L1364-L1455) · [dispatcher manual](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/spanning_tree.rs#L339-L380) · [P401](A00-P401-FIPS-V053-HUB-SPOKE-REKEY-AGE-PRECONDITION-2026-12-15.md) · [P403](A00-P403-FIPS-V053-MULTIPEER-HARNESS-MANUAL-TICK-CONTROL-2026-12-15.md).

## Ordem recomendada para P292-FIP-02

Para o hub H e spokes A/B/C, sobre as mesmas três arestas durante todo o cenário:

1. Chamar `run_tree_test_with_configs` com os configs P404/P401 e confirmar os três enlaces FMP.
2. Chamar `populate_all_coord_caches`; instalar um TUN receiver no hub e em cada spoke.
3. Para cada spoke, chamar `H.node.initiate_session(spoke_addr, spoke_pubkey)` e bombear os frames manualmente até `get_session` reportar `is_established()` em ambos os endpoints.
4. Fazer um preflight de payload distinto H→spoke e spoke→H por aresta; drenar os canais TUN e comparar as cargas exatas. Isso valida a rota FSP antes de medir rekey.
5. Depois do preflight, backdate por 31 s os dois `ActivePeer` de cada aresta, conforme P401. Reancorar o relógio FMP fake e capturar baseline dos contadores depois de todo setup, conforme P405/P406.
6. Executar T0–T4 do P399. Após cada cutover, repetir os payloads nos dois sentidos e os heartbeats autenticados P412, verificando por aresta índices/pending, plaintext e delta de recepção.

Os pacotes FSP de setup/data percorrem o dispatcher como frames FMP estabelecidos, não como `PHASE_MSG1`; portanto não consomem decisões do bucket de novos msg1 no observador P405. Ainda assim, capturar o baseline do observador depois do setup, para excluir qualquer tráfego de preparação e garantir que os deltas reflitam apenas T0–T4.

## Precisão de camada — P414

`PHASE_ESTABLISHED` e `PHASE_MSG1` nessa conclusão referem-se ao frame FMP externo. O setup de sessão FSP continua tendo fases internas `FSP_PHASE_MSG1/2/3`, encapsuladas em `SessionDatagram` e enviadas pelo enlace FMP estabelecido. O handshake interno é necessário para os witnesses de dados; apenas não chama o limiter externo que P405 observa. [Detalhe e fontes](A00-P414-FIPS-V053-FMP-OUTER-VS-INNER-FSP-PHASES-2026-12-15.md).

## Limites

Este roteiro comprova por leitura que os controles e acessos de teste existem; não comprova que a fixture multi-peer está implementada ou passa. P292-FIP-02 ainda exige execução no P35, recuperação/cutover de A/B/C e os resultados de tráfego por aresta. P35 e Gate A00 permanecem pendentes. Sem mudança em candidato, nota, seleção, dependência, ADR, arquitetura ou snapshot.
