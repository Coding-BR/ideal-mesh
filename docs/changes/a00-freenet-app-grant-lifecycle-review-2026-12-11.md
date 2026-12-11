# A00 P45 — ciclo de vida de app grants do Freenet

P45 aprofundou o fluxo de `app_grant` no Freenet v0.2.176. O token tem 256 bits de `OsRng`, é redigido/zerizado pelo tipo e somente seu SHA-256 é persistido. A aprovação é local e explícita; o token amarra uma conexão à identidade `WebApp(contract_id)`.

O grant persistido não tem TTL no caminho revisado: os 10 minutos expiram o pedido pendente, enquanto o grant dura até revogação. Revogar remove o registro, desfaz oferta pendente e fecha conexões vivas. O módulo deixa explícito que isso não isola processos maliciosos do mesmo usuário. O WebSocket pode encaminhar uma operação já selecionada antes de observar a revogação; o destino dessa operação não foi provado nem testado.

Relatório [P45](../analysis/A00-P45-FREENET-APP-GRANT-LIFECYCLE-REVIEW-2026-12-11.md). Leitura estática; testes/build upstream não executados; sem vulnerabilidade confirmada, nota ou adoção.
