# A00 P101 — snapshot de transporte na telemetria Freenet

- Revisado estaticamente o JSON de `transport_snapshot` no commit Freenet `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`.
- Registrada a atribuição pelo `peer_id` local, métricas agregadas de transporte e configuração padrão de 30 s; `0` desativa e o mínimo efetivo é 10 s.
- O schema observado não contém IP/`SocketAddr` nem IDs de peers remotos. Rótulos NAT sem endereço são limitados a oito amostras por janela; a variedade de métricas ainda pode revelar perfil de atividade e condições de rede associado ao nó.
- Atualizados README, CHANGELOG, ficha Freenet, inventário de candidatos, ETAPA-00 e revisão de prontidão P23. Sem mudança de nota, arquitetura, dependência ou snapshot.
- Sem build, teste, tráfego ou acesso ao collector; implantação, entrega, acesso e retenção permanecem não verificados.
