# A00 P473 — ensaio de conformidade de replay

O [P474](../changes/a00-p474-arm32-synthetic-replay-2026-12-15.md) executa os modelos sintéticos em ARM32 emulado.

O [ensaio Rust](../../tools/mesh-lab-observe/tests/fixtures/replay_conformance.rs) recebe os vetores P472 e uma função que cria um estado novo por caso. O adaptador implementa `ReplayState` com as operações `check` e `accept`. O resultado lista cada divergência com caso, índice da etapa a partir de zero, contador, valor esperado e valor observado.

O ensaio valida a estrutura completa antes de criar adaptadores. Recusa cabeçalhos, contadores, operações e casos inválidos. Use o [JSON fixado](../../tools/mesh-lab-observe/tests/fixtures/p292-fips-replay-v1.json) para preservar a cobertura revisada.

Um [modelo bitmap sintético](../../tools/mesh-lab-observe/tests/fixtures/replay_bitmap_model.rs) serve de controle independente do modelo de conjunto usado pelo gerador. Os testes introduzem separadamente o estreitamento em `check`, no avanço e na aceitação antiga. Cada mutação é detectada no caso correspondente.

Execute `cargo test --locked -p mesh-lab-observe --test replay_vectors` para verificar o ensaio local. A integração com a API real do candidato requer a bancada autorizada, execução ARM32 e controle 64-bit. As fixtures Noise/FMP autenticadas continuam separadas. A simulação de conversão para 32 bits não demonstra comportamento do candidato em ARM32.
