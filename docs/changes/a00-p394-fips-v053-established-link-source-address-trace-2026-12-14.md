# Registro de mudança — endereço de origem no limiter FMP (P394)

- **Data:** 14/12/2026.
- **Objetivo:** validar estaticamente se o harness hub-spoke de P393 apresenta ao hub o mesmo endereço que ficou associado ao peer ativo.
- **Escopo:** leitura do FIPS v0.5.3 pinado em `f4a5b4a8e61e340e6be7551608109a5c399f8353`, cobrindo `TestNode`, envio loopback, captura do `remote_addr`, promoção do peer e classificação do `msg1`.
- **Resultado:** confirmado que o seed outbound do hub registra o endereço do spoke, a promoção o preserva em `ActivePeer.current_addr`, e o loopback usa esse mesmo endereço como origem do rekey seguinte. A P393 não depende de endereço artificial para esse caminho.
- **Limites:** evidência estática apenas do harness loopback. Sem teste/build/tráfego e sem equivalência comprovada para UDP real. P292-FIP-02, P393 executável, seam, Gate A00 e P35 continuam pendentes.
- **Arquitetura:** sem mudança arquitetural, de código ou de dependências.
