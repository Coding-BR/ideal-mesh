# A00 P213 — rechecagem do baseline rust-libp2p

- **Objetivo e escopo:** atualizar a referência oficial do rust-libp2p e comparar os trechos de relay/Kademlia de `v0.57.1` com `master` `7105dc9163976f9e748880f6b31a1c8e0bd3fa95`.
- **Mudança:** criado o relatório [A00-P213](../analysis/A00-P213-RUST-LIBP2P-LATEST-RELEASE-RELAY-RECHECK-2026-12-13.md). `v0.57.1` continua sendo o release marcado `Latest`. No `master`, o off-by-one de circuitos foi corrigido e há teste-fonte; o teto de reservas ainda usa `>` e não tem teste de fronteira localizado. As fontes Kademlia de P140–P144 não tiveram mudanças relevantes no diff revisado.
- **Limite:** não executei testes/builds. O teste de circuitos no branch é apenas evidência-fonte; a correção não foi confirmada em release. Não muda nota, adoção ou arquitetura; Gate A00 segue pendente.
- **Arquivos/índices:** relatório P213, este registro, `CHANGELOG.md`, `docs/audit/ETAPA-00.md`, `docs/audit/CANDIDATOS.md`, `docs/audit/FICHA-RUST-LIBP2P.md` e `docs/audit/MATRIZ.md`.
