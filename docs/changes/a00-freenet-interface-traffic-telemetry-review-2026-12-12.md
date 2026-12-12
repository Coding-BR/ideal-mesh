# A00 P100 — tráfego de saída do host na telemetria Freenet

- Revisado estaticamente `shadow_iface_tx` e sua configuração no commit Freenet `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`.
- Registrado que, quando opt-in, o probe mede TX de todas as interfaces não-loopback no Linux, estima tráfego fora do contador Freenet e envia taxas agregadas por janela de 30 s associadas ao `peer_id`.
- Delimitada a precisão: interfaces virtuais podem duplicar contagem e o valor `op` não identifica processo/destino; o upstream trata como limite superior em hosts com containers. `false` via CLI/env não desliga `true` persistido.
- Atualizados ficha Freenet, candidatos, ETAPA-00, prontidão A00, README e changelog. Sem mudança de nota, arquitetura, dependência ou snapshot.
- Sem build, teste, medição de host, tráfego ou acesso ao collector.
