# A00 P472 — vetores independentes da janela de replay

O [ensaio P473](A00-P473-REPLAY-CONFORMANCE-2026-12-15.md) executa os vetores por um adaptador de estado.

Os [vetores JSON](../../tools/mesh-lab-observe/tests/fixtures/p292-fips-replay-v1.json) cobrem cinco sequências de estado para [P292-FIP-01](A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md). O [gerador Rust](../../tools/mesh-lab-observe/tests/fixtures/p292_replay_vectors.rs) usa um conjunto de contadores aceitos como modelo de referência. A janela tem 2048 posições conforme o pin FIPS v0.5.3.

| Sequência | Verificação |
| --- | --- |
| `boundary-and-duplicates` | Borda da janela, duplicatas e chegada fora de ordem. |
| `check-large-distance` | Rejeição do counter antigo após salto superior a 32 bits. |
| `advance-large-distance` | Limpeza lógica da janela após salto grande. |
| `direct-stale-accept` | Chamada direta fora da janela preserva os counters recentes. |
| `u64-boundary` | Comparações próximas a `u64::MAX` sem overflow. |

Cada caso começa com estado vazio. A operação `check` compara o resultado booleano com `expected`. A operação `accept` atualiza o estado. Os contadores são strings decimais para preservar os 64 bits em consumidores JSON.

O caso `direct-stale-accept` chama `accept` diretamente para examinar a guarda interna. As fixtures autenticadas Noise e FMP devem respeitar a ordem de validação e autenticação descrita em [P372](A00-P372-P292-FIP01-ARM32-CRITERION-CORRECTION-2026-12-14.md).

Para reproduzir a geração, compile o gerador com `rustc --edition=2024` e capture sua saída padrão. A suíte `cargo test --locked -p mesh-lab-observe --test replay_vectors` confere o JSON fixado e os resultados explícitos do modelo.

Uma futura execução autorizada deve adaptar cada sequência à API real do candidato, registrar o alvo e a largura de `usize`, e comparar cada resultado. Os testes autenticados e o controle 64-bit continuam necessários. Os vetores não executam o candidato e não comprovam o resultado em ARM32.
