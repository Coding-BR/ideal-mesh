# A00 P210 — rollout da assinatura do bootstrap Freenet

- **Objetivo e escopo:** revalidar P149/P151 no `main` atual do Freenet core, no mirror de `freenet/web` e no instalador servido publicamente.
- **Mudança:** criado [A00-P210](../analysis/A00-P210-FREENET-BOOTSTRAP-SIGNATURE-ROLLOUT-RECHECK-2026-12-13.md). O core `main` integrou #6829 e agora tenta `.sshsig` via OpenSSH, mas mantém retorno de sucesso quando assinatura/verificador faltam. O site e o endpoint ao vivo continuam byte a byte no mirror antigo, sem o novo fluxo; a release mais recente observada, `v0.2.177`, não inclui `.sshsig`.
- **Limites:** endpoint consultado por GET somente leitura; sem execução de scripts, instaladores, testes ou artefatos. O rollout pode mudar após a observação. P149 segue aberto, sem mudança de nota/adoção.
- **Arquivos/índices:** relatório P210, este registro, `CHANGELOG.md`, `docs/audit/CANDIDATOS.md`, `docs/audit/ETAPA-00.md`, `docs/audit/FICHA-FREENET.md` e `docs/audit/MATRIZ.md`.
