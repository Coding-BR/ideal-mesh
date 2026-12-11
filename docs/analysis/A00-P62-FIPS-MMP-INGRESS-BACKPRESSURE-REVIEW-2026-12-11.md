# A00 P62 — MMP, congestionamento e controle de ingresso no FIPS

Data: 11/12/2026.

## Objetivo, escopo e aceite

Objetivo: verificar se MMP/ECN ou os limitadores configuráveis do FIPS reduzem, descartam ou limitam o fluxo de `DataPacket` autenticado que alimenta a fila mesh→TUN sem capacidade finita observada em P59.

Escopo: leitura estática do FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; RX de sessão FSP, coleta e processamento de relatórios MMP, sinalização ECN no encaminhamento, configuração e chamada dos limitadores de handshake/session setup. Referências: [registro MMP antes do dispatch de sessão](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/session.rs#L670-L740), [estado e relatórios do receiver MMP](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/proto/mmp/receiver.rs#L246-L370), [processamento de ReceiverReport](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/proto/mmp/metrics.rs#L161-L330), [tratamento de ReceiverReport na sessão](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/session.rs#L2062-L2125), [CE no encaminhamento de trânsito](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/forwarding.rs#L120-L190), [detecção de congestionamento para CE](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/dataplane/forwarding.rs#L595-L650), [configuração de rate limits e ECN](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/node.rs#L77-L160), [admissão de SessionSetup](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/session.rs#L835-L900), [tipos e construção dos limitadores](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/mod.rs#L22-L38). Não foram executados build, testes ou runtime.

Aceite: determinar se os mecanismos examinados impõem ao caminho autenticado uma cota local de pacotes/bytes, descartam ingresso sob congestionamento ou limitam a fila de saída para o TUN.

## Evidências

| Mecanismo | Evidência | Conclusão limitada |
|---|---|---|
| Registro MMP no RX | Após decrypt FSP e remoção do cabeçalho interno, `record_recv` acumula contadores, bytes, reordenação, jitter e CE antes do dispatch. Em seguida, `DataPacket` é descomprimido e enviado a `tun_tx`. | A coleta MMP observa o pacote; no trecho de entrada, ela não consulta uma cota nem impede o dispatch ao TUN. |
| ReceiverReport | `process_receiver_report` atualiza RTT/SRTT, perda, entrega, goodput e tendências. O handler usa SRTT para ajustar intervalos dos próprios relatórios MMP e da notificação Path MTU. | A resposta ajusta temporização de controle; não reduz a taxa de `DataPacket` recebida nem impõe admissão por pacote/bytes. |
| ECN | A detecção de congestionamento compara métricas do próximo salto e drops de transporte; a ação do encaminhamento é definir CE no datagrama. No destino, o caminho de sessão marca o cabeçalho IPv6 como ECN-CE e incrementa métrica. | A sinalização informa congestionamento e pode orientar peers cooperativos; o FIPS não pausa nem descarta por isso o `DataPacket` autenticado no caminho revisto. |
| Rate limits | `RateLimitConfig` contém buckets de handshake, msg1 em link estabelecido e `SessionSetup` que abre sessão. `try_admit` é chamado em `handle_session_setup`; os tipos no `Node` não incluem limitador geral de `DataPacket`. | Esses controles protegem estabelecimento/abertura de sessão, não o tráfego contínuo de sessão autenticada. |
| Destino mesh→TUN | O caminho continua chamando `tun_tx.send(packet)` descrito em P59; MMP não adiciona capacidade ao canal, orçamento de bytes, backpressure ou descarte local na fronteira. | A ausência de limite finito identificada em P59 permanece para o escopo examinado. |

## Resultado e classificação

**Não foi encontrado controle local de ingresso MMP/ECN que limite a fila mesh→TUN ou a taxa de `DataPacket` autenticado.** MMP mede e relata; ECN marca tráfego em trânsito; os buckets configuráveis encontrados limitam handshakes e aberturas de sessão. Esses mecanismos podem influenciar a escolha de rota ou o comportamento de um emissor cooperativo, mas não constituem limite imposto pelo receptor a um peer estabelecido.

P59 permanece como risco condicional de pressão de memória: uma sessão autenticada pode produzir pacotes enquanto o consumidor TUN/app-owned consome mais devagar, e a fila em questão não tem capacidade máxima. Esta revisão reduz uma incerteza específica registrada em P59, mas não reproduz crescimento de memória nem mede taxas, limites de transporte/SO, frequência de congestionamento ou comportamento de emissores externos. Não conclui exploração remota sem credenciais válidas e não atribui severidade CVSS.

## Limites e decisão

- Revisão estática somente no commit FIPS indicado; nenhuma alteração upstream.
- Não foram executados build, testes, fuzzing, benchmark ou runtime.
- A revisão cobre os mecanismos MMP/ECN e rate limits identificados no código FIPS; não prova a ausência de política adicional em um embedder ou aplicação que use a biblioteca.
- A fila intermediária worker→`rx_loop` é uma fronteira separada e está documentada em [P63](A00-P63-FIPS-DECRYPT-FALLBACK-QUEUE-REVIEW-2026-12-11.md).
- Sem mudança de arquitetura: ADRs, snapshots e topologia mantidos.
