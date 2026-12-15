# Registro de mudança — envio de rekey pelo endereço do peer ativo (P395)

- **Data:** 14/12/2026.
- **Objetivo:** confirmar estaticamente que o rekey da fixture de P393 usa o endereço de peer ativo cuja correspondência foi estabelecida em P394.
- **Escopo:** `check_rekey`, `initiate_rekey`, caminho de retry e entrega de origem pelo `LoopbackTransport` no FIPS v0.5.3, SHA `f4a5b4a8e61e340e6be7551608109a5c399f8353`.
- **Resultado:** `check_rekey` chama `initiate_rekey`; esta lê `current_addr` do peer e envia o msg1 ao endereço no mesmo transporte. O retry também lê o endereço atual. Com loopback, a origem recebida é o `my_addr` do spoke, igual ao endereço guardado no hub por P394.
- **Limites:** valida a cadeia do harness por leitura estática; não executa teste/build/tráfego, não prova competição/refill/recuperação nem equivalência com UDP real. P292-FIP-02, Gate A00 e P35 continuam pendentes.
- **Arquitetura:** sem mudança arquitetural, de código ou de dependências.
