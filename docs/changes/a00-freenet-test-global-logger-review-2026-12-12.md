# Registro de alteração — A00 P185

- **Data:** 12/12/2026.
- **Objetivo:** revisar o PR Freenet #6828 sobre logger global em teste de biblioteca e atualizar o estado de itens upstream que mudaram desde P183/P184.
- **Escopo:** Freenet main `c5f6a27ac3edb3d37284f4fe73795a2d46043dfc`, PR #6828 head `c1418898281d59db8b69fbed9b50827a8c63757a`, issue #6823, guard em `config.rs`, teste de simulação em `node/testing_impl.rs`; triagem da #6140/#6805 e rechecagem de #6826.
- **Resultado:** a chamada de `set_logger` dentro de teste instala subscriber global DEBUG, e o upstream relata cerca de 12 GB/101 milhões de linhas em `cargo test -p freenet --lib`. A PR remove a chamada e adiciona uma varredura textual de call sites; essa varredura não equivale a análise sintática e pode perder chamadas quebradas entre linhas ou invocadas por alias.
- **Rechecagens:** o timer zero descrito pela draft #6140 já está desativado no main pela opção `None`/`pending()` após #6805 merged. O primeiro conjunto de #6826 também está no main, mas `v0.2.177` continua sem `.sshsig` e o instalador ainda prossegue por checksum quando não há verificador/asset; a PR #6826 segue aberta com um commit de gate pendente.
- **Verificação:** leitura estática de issue, PR, diff e arquivos upstream fixados por SHA. Testes upstream são declarações da PR; nenhum teste, build, benchmark ou instalador foi executado nesta revisão.
- **Decisão:** registrar o problema como disponibilidade do fluxo de desenvolvimento e manter a limitação do guard. Não altera nota nem seleção; matriz N/D e Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** [A00-P185-FREENET-TEST-GLOBAL-LOGGER-REVIEW-2026-12-12.md](../analysis/A00-P185-FREENET-TEST-GLOBAL-LOGGER-REVIEW-2026-12-12.md).
