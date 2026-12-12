# G0 — validação da governança por CI

- **Data:** 12/12/2026
- **Objetivo e escopo:** registrar o run público do workflow de arquitetura para o commit `d326cf4`, limitado à ferramenta local de governança e aos snapshots/atlas.
- **Mudança:** acrescentado o relatório [`G0-CI-GOVERNANCE-VALIDATION-2026-12-12`](../analysis/G0-CI-GOVERNANCE-VALIDATION-2026-12-12.md) e atualizado o estado atual em `G0-A00-START`, `ETAPA-00` e `VALIDACAO-ENTREGA`.
- **Evidência:** GitHub Actions run #139 concluído com sucesso. O workflow desse commit declara formatação, `cargo test --locked --workspace`, comandos `mesh-architecture check`, `diff 0.8 0.9` e `atlas`, usando toolchain Rust 1.100.1. Logs detalhados não são públicos sem autenticação.
- **Limites:** runner `ubuntu-latest`; nenhuma validação de candidatos upstream, protocolo de rede, plataforma móvel/ARM64, desempenho ou segurança real. Não houve nova execução manual.
- **Verificação:** leitura do estado público do run e do workflow correspondente no mesmo commit. Nenhum teste/build foi executado localmente neste trabalho.
- **Decisão:** G0 da ferramenta de governança validado para `d326cf4`; A00 continua PENDENTE e matriz N/D.
- **Arquitetura e snapshots:** sem mudança arquitetural; run exercitou os snapshots existentes.
