# Registro A00 P422 — unsubscribe do Freenet main

Data: 15/12/2026.

- **Objetivo:** explicar o delta #6835 que P421 encontrou na branch móvel Freenet.
- **Escopo:** leitura estática do commit c34225a5, dos caminhos de client handler, accounting de interesse e testes-fonte.
- **Resultado:** documentado o fluxo Unsubscribe, o lock por cliente/contrato, a remoção seletiva de interesse, o contrato de ordenação para o cliente e os cenários de teste-fonte existentes.
- **Limite:** o código também identifica um caminho preexistente de auto-subscribe Delegate sem refcount correspondente; testes não foram executados; nada disso substitui o pin v0.2.177 ou fecha P149/P292.
- **Impacto:** evidência apenas para o papel Freenet de serviços/contratos; sem nota, seleção, SPEC ou arquitetura alteradas.

[Análise P422](../analysis/A00-P422-FREENET-UNSUBSCRIBE-BRANCH-STATIC-REVIEW-2026-12-15.md) · [P421](../analysis/A00-P421-UPSTREAM-BRANCH-HEAD-RECHECK-2026-12-15.md) · [P292](../analysis/A00-P292-COMPARATIVE-VALIDATION-PLAN-2026-12-14.md).
