# Registro de mudança — recheck de propostas de cota de reservas Relay (P266)

- **Data:** 14/12/2026.
- **Objetivo:** verificar se os limites por peer e de renovação global de reservas Relay foram corrigidos nos pins atuais e identificar propostas upstream relacionadas.
- **Escopo:** fonte do rust-libp2p `master` `7105dc9`, release `v0.57.1`, PRs #6365/#6849, diffs, comentários e checks públicos.
- **Resultado:** `master` ainda usa `>` no limite por peer e rejeita renovação quando o total já alcança `max_reservations`. #6365 propõe `>=` e regressão per-peer, mas está aberto, 263 commits atrás e sem CI de teste visível. #6849 propõe permitir renovação no teto global e relata testes locais; permanece aberto, e os workflows públicos consultados aparecem como `action_required`/`startup_failure`.
- **Arquivos:** relatório P266; recheck histórico P213; `docs/audit/FICHA-RUST-LIBP2P.md`; `README.md`; `CHANGELOG.md`; `docs/audit/ETAPA-00.md`; `docs/audit/MATRIZ.md`; `docs/audit/CANDIDATOS.md`; este registro.
- **Verificação:** `git ls-remote` para `master` e `v0.57.1`; inspeção estática da fonte no SHA; API pública GitHub para estado, diff, comentários, revisões, commits e ações dos PRs; `git diff --check`. Nenhum checkout de PR, teste ou build foi realizado.
- **Decisão e limites:** propostas abertas não contam como correções integradas ou lançadas. Sem alteração de notas, dependências, seleção, ADR, snapshot ou arquitetura; matriz N/D e Gate A00 PENDENTE.
