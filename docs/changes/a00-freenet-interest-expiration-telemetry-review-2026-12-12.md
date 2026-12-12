# A00 P98 — relação contrato-peer em eventos de expiração Freenet

- Revisado estaticamente `interest_expired` e o snapshot de saúde de interesses no commit Freenet `b1676a8b520875bfdfbfcdb77ef9cd6a73c517ac`.
- Registrado que o evento por entrada liga contrato e peer, sem `peer_id` local no envelope; a varredura ocorre a cada 60 s e o evento operacional está sujeito ao limite de 10/s.
- Diferenciado o snapshot de saúde, que contém contagens agregadas sem IDs, e delimitadas correlação de origem, omissões por rate limit e governança do collector como não verificadas.
- Atualizados ficha Freenet, candidatos, ETAPA-00, prontidão A00, README e changelog. Sem mudança de nota, arquitetura, dependência ou snapshot.
- Sem builds, testes, tráfego de rede ou acesso ao collector.
