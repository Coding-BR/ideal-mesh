# Registro de alteração — A00 P189

- **Data:** 12/12/2026 (America/Sao_Paulo).
- **Objetivo:** analisar o aviso do Claude PR Rule Review em #6829 e a fronteira de confiança do workflow que revisa PRs externos.
- **Escopo:** leitura estática de `.github/workflows/claude-pr-review.yml` em `c5f6a27`, execução Actions para `cb16e61` e documentação pública da action.
- **Resultado:** `allowed_non_write_users='*'` ignora a checagem de escrita do autor e gera um aviso esperado pela action. O workflow usa `pull_request_target`, secrets, token GitHub do job e escopos `pull-requests`, `issues` e `statuses` com escrita; busca o head como objeto Git sem checkout, restringe Claude a ferramentas de leitura e nega caminhos comuns de credenciais. Não foi confirmada execução do código da PR nem exfiltração; prompt injection continua risco residual. A action usa tag mutável `@v1`.
- **Verificação:** a execução 49047464993 concluiu Claude PR Rule Review com sucesso e anotação de segurança; Claude Rule Review e Fmt também aparecem como concluídos com sucesso. Nenhum workflow, script ou teste foi executado localmente.
- **Decisão:** manter como risco residual de CI assistida por modelo, sem CVSS ou mudança de adoção. Matriz N/D e Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** [A00-P189-FREENET-CLAUDE-PR-REVIEW-WORKFLOW-TRUST-BOUNDARY-REVIEW-2026-12-12.md](../analysis/A00-P189-FREENET-CLAUDE-PR-REVIEW-WORKFLOW-TRUST-BOUNDARY-REVIEW-2026-12-12.md).
