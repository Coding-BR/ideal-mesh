# A00 P475 — driver de reconexão FMP

O [driver Rust](../../tools/mesh-lab-observe/tests/fixtures/fmp_rekey_scenario.rs) implementa a agenda [P399](A00-P399-FIPS-V053-FMP-RETRY-SPACING-TRACE-2026-12-15.md) por meio da interface `Adapter`. O adaptador futuro fornece observações do sistema sob teste. O driver escolhe A, B e C pela ordem de entrega inicial, preservando a identidade dos três spokes durante a sequência.

## Contrato do adaptador

- `Prepare` estabelece os três enlaces, envelhece os seis registros ActivePeer, mantém o hub como respondedor e inicia os três rekeys. O adaptador fixa a base dos retries após os envios e reancora o relógio do limiter sem mudar seus tokens. Os contadores observados começam após o setup.
- `SetClocks` controla separadamente o instante do bucket e o deslocamento da base de retry. O avanço do bucket preserva o instante de refill anterior. O loop RX permanece desligado.
- `DeliverInitial` e `DeliverRetry` entregam um pacote ao handler real e capturam a classe e a decisão da mesma instância do limiter. Em T0, o primeiro msg2 é descartado após guardar uma cópia para comparação. O identificador pending e os bytes de msg2 ficam apenas em memória de teste.
- `Retry` chama o driver de resend apenas no spoke indicado e observa envio, ordinal e próxima deadline. `DropQueued` retira o pacote após o envio bem-sucedido e antes do handler do hub.
- `Counts` retorna deltas do observador test-only desde o setup. `CompleteAndExchange` entrega a resposta, conduz o cutover e verifica dados autenticados e heartbeat em ambos os sentidos.

O driver exige uma admissão e duas recusas por taxa em T0. A perda de A em T1 não altera os deltas. B progride em T2, A recupera em T3 o mesmo pending e os mesmos bytes de msg2, e C progride em T4. O total esperado é quatro admissões, duas recusas por taxa e zero recusas por pending.

## Verificação e limites

Os [testes sintéticos](../../tools/mesh-lab-observe/tests/fmp_rekey_scenario.rs) usam uma sequência de observações pré-definida. Controles negativos exercitam classe, identidade, relógios, deadline, perda, pending, resposta e heartbeat. Eles verificam a lógica do driver. A integração com FIPS exige adaptação autorizada aos pontos test-only descritos em [P396](A00-P396-FIPS-V053-TEST-CLOCK-OBSERVER-COMPATIBILITY-2026-12-15.md).

Execute `cargo test --locked -p mesh-lab-observe --test fmp_rekey_scenario` para testar o driver. P292-FIP-02 continua pendente de execução no candidato em bancada aprovada.
