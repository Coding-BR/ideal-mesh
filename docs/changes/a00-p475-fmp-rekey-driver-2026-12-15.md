# A00 P475 — roteiro executável de reconexão FMP

- **Objetivo** — traduzir a agenda P399 para um driver de teste com adaptador explícito.
- **Escopo** — driver Rust e respostas sintéticas de controle. Não importar código FIPS nem executar candidatos.
- **Riscos** — o adaptador futuro precisa observar o limiter e as sessões reais. Respostas sintéticas só verificam o driver.
- **Interfaces** — ações de relógio, entrega, perda, retry e conclusão, com observações tipadas.
- **Aceite** — conferir decisões e deltas T0–T4, resposta repetida de A, deadlines, cutover e tráfego nos dois sentidos. Rejeitar controles negativos.
- **Arquitetura** — sem alteração de protocolo ou dependências.
- **Reversão** — remover o driver e seus testes e referências.

## Verificação

A formatação e a suíte offline do workspace passaram em Linux. Os dois testes do driver passaram separadamente. O controle positivo consumiu toda a sequência com papéis de peer atribuídos pela entrega inicial. Os controles negativos detectaram divergências de setup, classe, identidade, deadline, perda, pending, resposta e heartbeat.

[Contrato do adaptador](../analysis/A00-P475-FMP-REKEY-DRIVER-2026-12-15.md). O sistema FIPS não foi executado. A execução P292-FIP-02 segue pendente.
