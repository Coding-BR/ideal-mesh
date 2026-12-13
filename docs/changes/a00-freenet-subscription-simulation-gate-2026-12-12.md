# Registro de alteração — A00 P186

- **Data:** 12/12/2026.
- **Objetivo:** atualizar o estado da evidência ponta a ponta da PR Freenet #6789 após diagnóstico do setup exploratório no issue #6808.
- **Escopo:** status público da #6789, correção da capacidade de conexões do gateway em dois seeds e dados de renovação publicados no issue #5564. Complementa P184.
- **Resultado:** o sweep inicial foi confundido por nós que nunca entraram no anel porque o gateway compartilhava o limite de cinco conexões dos peers. Segundo o autor, com gateway em 30 dois seeds deixam de ter assinantes stale e nós com zero conexões; o main ainda relata `unlinked_hosts` 1 e 2. Falta comparar os mesmos seeds com e sem o patch e automatizar asserções de entrega/vínculo. A PR continua aberta e adiada além do freeze de 13/12. A fila de `freenet-hosted` já excede o cap de 10 tentativas por tick segundo dados upstream.
- **Verificação:** páginas públicas da PR/issues e refs consultadas; nenhum branch foi baixado. Nenhum teste, build, benchmark ou execução externa foi realizado.
- **Decisão:** manter P184 aberto; reconhecer o controle de topologia como avanço de diagnóstico, sem chamar de validação causal. Nenhuma nota muda, matriz N/D e Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** [A00-P186-FREENET-SUBSCRIPTION-SIMULATION-GATE-RECHECK-2026-12-12.md](../analysis/A00-P186-FREENET-SUBSCRIPTION-SIMULATION-GATE-RECHECK-2026-12-12.md).
