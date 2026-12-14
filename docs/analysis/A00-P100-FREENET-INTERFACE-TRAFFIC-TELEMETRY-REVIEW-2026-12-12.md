# A00 P100 — tráfego de saída do host na telemetria Freenet

## Escopo

Leitura estática de `freenet-core` `v0.2.176`, commit `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`, focada no probe `shadow_iface_tx`, sua configuração e seu payload remoto. Nenhum host foi medido; não houve build, teste, tráfego ou acesso ao collector.

## Achados

- O probe é separado e opt-in: `iface-tx-enabled` é `false` por padrão. Só é iniciado quando a telemetria principal está ligada, o nó não é ambiente de teste e a flag está ligada ([config.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/config.rs#L5318-L5342), [gate](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/node/p2p_impl.rs#L1017-L1063)).
- Em Linux, lê `/proc/net/dev` uma vez por segundo e soma os bytes TX de todas as interfaces não-loopback, inclusive virtuais. Subtrai o contador acumulado de bytes enviados pelo transporte Freenet para estimar `op_tx`, tráfego de saída que não pertence ao contador próprio do Freenet ([shadow_iface_tx.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/transport/shadow_iface_tx.rs#L1-L47), [leitura e cálculo](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/transport/shadow_iface_tx.rs#L162-L226)).
- A cada janela de 30 s com leituras válidas, emite médias, p50 e máximos de `total_tx_bytes_per_sec`, `freenet_own_tx_bytes_per_sec` e `op_tx_bytes_per_sec`, mais janela e número de amostras. O evento carrega o `peer_id` local como atributo ([janela](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/transport/shadow_stats.rs#L45-L45), [emissão e esquema](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/transport/shadow_iface_tx.rs#L250-L299), [atributo](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L848-L860)). O payload não identifica processos, destinos, portas ou conteúdo.
- A documentação do upstream diz que gateways de produção habilitam a flag; porém a configuração de deployment não foi verificada. A ocorrência `iface-tx-enabled = true` localizada no checkout fica no fixture de teste `RELEASED_CONFIG_TOML`, não comprova uma configuração real em produção.
- Se o arquivo persistido contiver `true`, o merge força a flag efetiva para `true`; um `false` via CLI/env não consegue desligá-la. O código comenta que a flag tem o mesmo merge unidirecional do reference ping ([config.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/config.rs#L1438-L1452)).

## Precisão e impacto

O evento associa ao nó estimativas da transmissão total do host e da diferença atribuída a tráfego fora do contador Freenet. Isso pode revelar padrões de atividade de outras aplicações no mesmo host, embora não informe qual processo ou destino gerou os bytes. A própria fonte alerta que interfaces virtuais podem contar o mesmo pacote mais de uma vez e que o contador Freenet mede payload UDP enquanto o contador da interface inclui cabeçalhos; portanto, em hosts com containers, `op_tx` pode ser apenas um limite superior, não uma atribuição precisa ([caveats no código](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/transport/shadow_iface_tx.rs#L28-L47)).

O collector recebe essas taxas associadas ao `peer_id` quando o probe está habilitado. Acesso, retenção, entrega efetiva e configurações reais de gateways não foram verificados. Não há conclusão de vulnerabilidade nem envio de conteúdo de tráfego demonstrado.

## Aplicação ao Ideal Mesh

Não coletar métricas de rede do host inteiro remotamente por padrão. Se necessárias, limitar interfaces e escopo ao processo do Ideal Mesh, ou descrever claramente que a métrica inclui tráfego de outros aplicativos. Fazer com que `false` explícito em CLI/env desligue uma opção persistida como `true`, e distinguir a autorização para medir localmente da autorização para exportar os resultados. P100 é recomendação de revisão, não implementação.

Sem mudança de arquitetura, nota, seleção ou snapshot. A matriz continua N/D e o gate A00 permanece PENDENTE.

## Recheck P264 — 14/12/2026

P264 confirma no release `v0.2.177` e no `main` atual que a flag continua `false` por padrão, mas `true` persistido ainda vence o estado falso/ausente CLI/env. A coleta de TX não-loopback Linux, o rollup ligado a `peer_id` e o caveat de interface virtual permanecem nos pins atuais; configuração real de gateways não foi verificada. [P264](A00-P264-FREENET-PROBE-OPT-OUT-PRECEDENCE-RECHECK-2026-12-14.md).
