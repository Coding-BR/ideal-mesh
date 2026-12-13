# A00 P214 — resultado CI dos limites Relay

- **Objetivo e escopo:** consultar os jobs públicos de CI do rust-libp2p `master` no SHA `7105dc9163976f9e748880f6b31a1c8e0bd3fa95` para confirmar execução do teste de fronteira do Circuit Relay.
- **Mudança:** criado o relatório [A00-P214](../analysis/A00-P214-RUST-LIBP2P-RELAY-CI-RESULT-RECHECK-2026-12-13.md). O job `Test libp2p-relay` passou, incluindo `cargo test --package "$CRATE" --all-features`; o job `Test libp2p-kad` também passou. O workflow geral falhou em `cargo-deny`, e o workflow de interoperabilidade falhou nos jobs native e hole-punch, enquanto Chromium passou.
- **Limite:** logs completos do cargo-deny retornaram 403 por exigir permissão administrativa; os erros de interoperabilidade só expõem saída 1 nesta consulta. Não atribuir esses resultados ao patch do relay. Nenhum teste/build foi executado localmente.
- **Decisão:** `master` tem correção e teste de circuitos executados, mas reservas seguem com N+1; o release estável `v0.57.1` ainda tem ambos os limites. Sem nota ou adoção; Gate A00 pendente.
- **Arquivos/índices:** relatório P214, este registro, `CHANGELOG.md`, `docs/audit/ETAPA-00.md`, `docs/audit/CANDIDATOS.md`, `docs/audit/FICHA-RUST-LIBP2P.md` e `docs/audit/MATRIZ.md`.
