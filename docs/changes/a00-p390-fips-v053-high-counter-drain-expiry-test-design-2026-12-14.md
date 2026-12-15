# Registro de mudança — counter RX alto e expiração do drain FIPS (P390)

- **Data:** 14/12/2026.
- **Objetivo:** complementar P292-FIP-04 com o caso em que uma sessão FMP contendo counter RX autenticado H expira durante drain e é seguida por outro handshake.
- **Escopo:** leitura estática do FIPS v0.5.3 no SHA `f4a5b4a8e61e340e6be7551608109a5c399f8353`, em particular `node/tests/stored_msg2.rs`, `node/handlers/rekey.rs` e `peer/active.rs`.
- **Resultado:** a fixture existente cobre drain de 10 s expirado após 12 s, próxima msg1, adoção do pending e liberação do índice anterior. Ela não semeia nem verifica H. P390 propõe combinar esse caminho com o counter autenticado e a janela por época descritos em P388.
- **Limites:** desenho estático; nenhum teste/build/tráfego executado. Sem alteração de código candidato ou snapshot de arquitetura. Setter de teste, execução, Gate A00 e P35 continuam pendentes.
- **Verificação:** source pinado em checkout local limpo; leitura da fixture de expiração, limpeza de `previous_session`/índice e acesso de teste da sessão Noise.
