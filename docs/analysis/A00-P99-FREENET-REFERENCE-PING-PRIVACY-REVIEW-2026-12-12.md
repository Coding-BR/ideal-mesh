# A00 P99 — probe DNS externo e precedência de configuração Freenet

## Escopo

Leitura estática de `freenet-core` `v0.2.176`, commit `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`, limitada ao `shadow_reference_ping`, ao gate de inicialização e ao merge da flag `reference-ping-enabled`. Nenhum nó foi iniciado; não houve DNS, tráfego, build, teste ou acesso ao collector.

## Achados

- A flag separada `reference-ping-enabled` é `false` por padrão. O probe só inicia quando a telemetria principal está ligada, o nó não é ambiente de teste e a flag está ligada ([config.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/config.rs#L5298-L5315), [gate em p2p_impl.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/node/p2p_impl.rs#L1008-L1058)).
- Quando ativo, o nó envia uma consulta DNS A por UDP a cada segundo para `1.1.1.1:53`, usando o nome fixo `freenet.org`. O destino é uma constante nesta versão; o próprio código o descreve como Cloudflare Public DNS. A consulta não contém dados fornecidos pelo usuário ([reference_ping.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/transport/reference_ping.rs#L21-L65), [loop e envio](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/transport/reference_ping.rs#L124-L217)).
- Com amostras válidas, o evento `shadow_reference_ping` é emitido em rollups da janela RTT de 30 s. O corpo inclui alvo, medidas de RTT/inflação e número de amostras; o `peer_id` local é passado como atributo do evento ([emissão/corpo](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/transport/reference_ping.rs#L299-L349), [atributo peer_id](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/tracing/telemetry.rs#L848-L860)). Se não houver amostras válidas na janela, o rollup é omitido.
- O merge da flag não preserva uma escolha explícita `false`: quando o arquivo contém `true`, `ConfigArgs::build` força o valor efetivo para `true`; `false` de CLI/env é indistinguível do default e não vence esse arquivo ([config.rs](https://github.com/freenet/freenet-core/blob/b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac/crates/core/src/config.rs#L1424-L1452)). Para desligar o probe nesse caso, é necessário alterar o arquivo ou desligar a telemetria principal. Isso é uma limitação do opt-out, não evidência de que o probe rode com a flag efetivamente falsa.
- Comentários upstream dizem que gateways de produção ligam a flag, mas as configurações de deployment não foram verificadas nesta revisão. A ocorrência `true` localizada na árvore auditada está em fixture de teste de configuração, não é prova da configuração de um gateway em produção.

## Impacto e limites

O resolver DNS externo observa o IP de origem e o horário das consultas; a consulta fixa identifica a medição como tráfego do probe, mas não expõe conteúdo de usuário. Separadamente, o collector de telemetria recebe o `peer_id` do nó, o alvo fixo e métricas de RTT em janelas curtas. O evento ajuda a estimar contenção local da uplink, porém associa uma série temporal de conectividade externa a uma identidade persistente de peer. Configuração real de gateways, políticas do resolver e governança/retention do collector não foram verificadas. Não há conclusão de vulnerabilidade ou efeito na decisão de roteamento: o código declara o sinal como observação.

## Aplicação ao Ideal Mesh

Não iniciar probes externos de conectividade automaticamente. Quando uma medição externa for necessária, exigir opt-in separado, permitir um alvo escolhido pelo operador e garantir que `false` explícito em CLI/env possa desligar uma opção persistida como `true`. Separar também o consentimento para enviar o resultado ao collector remoto do consentimento para realizar a consulta de rede. P99 é recomendação de revisão, não implementação.

Sem mudança de arquitetura, nota, seleção ou snapshot. A matriz continua N/D e o gate A00 permanece PENDENTE.

## Recheck P264 — 14/12/2026

P264 confirma no release `v0.2.177` e no `main` atual que a flag continua `false` por padrão, mas `true` persistido ainda vence o estado falso/ausente CLI/env. A consulta fixa e o rollup associado a `peer_id` permanecem nos pins atuais; configuração real de gateways não foi verificada. [P264](A00-P264-FREENET-PROBE-OPT-OUT-PRECEDENCE-RECHECK-2026-12-14.md).
