# A00 — escopo FMP/FSP e posse da replay window

**Objetivo:** corrigir a referência de camada em P82 e verificar a autoridade da janela no offload Unix.

**Escopo/interfaces:** `EncryptedHeader`/decrypt FMP, `FspEncryptedHeader`/decrypt FSP, `ReplayWindow`, `OwnedSessionState` e shards de decrypt, rekey local de FMP e FSP no FIPS v0.5.3 fixado em P84.

**Resultado:** o narrowing comum afeta counters dos dois layers em ARM32. O worker mantém uma autoridade serial por sessão FMP; o decrypt FSP segue no RX. O rekey FMP também usa counter de envio local. Comentários do topo do worker dizem FMP+FSP, mas a implementação atual do fast path processa FMP somente. Sem runtime ou teste.

**Aceite desta análise:** mapear ambos os headers até a janela e seguir a posse da janela no fast path. `git diff --check`; sem build, testes ou runtime.
