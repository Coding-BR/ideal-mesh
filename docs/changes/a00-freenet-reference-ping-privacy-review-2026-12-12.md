# A00 P99 — probe DNS externo Freenet

- Revisados estaticamente o gate e o fluxo `shadow_reference_ping` no commit Freenet `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`.
- Registrado que o opt-in envia uma consulta DNS UDP fixa a `1.1.1.1:53` por segundo e associa rollups de RTT de 30 s ao `peer_id` local; a consulta usa `freenet.org` fixo e não inclui dados do usuário.
- Identificada precedência assimétrica: `true` no arquivo vence `false` explícito via CLI/env. Comentários de gateway foram separados de configuração de deployment efetivamente verificada.
- Atualizados ficha Freenet, candidatos, ETAPA-00, prontidão A00, README e changelog. Sem mudança de nota, arquitetura, dependência ou snapshot.
- Sem nó iniciado, DNS, tráfego, builds, testes ou acesso ao collector.
