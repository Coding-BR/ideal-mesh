# Registro de alteração — A00 P184

- **Data:** 12/12/2026.
- **Objetivo:** avaliar a correção proposta no Freenet PR #6789 para renovação de leases em local-hit e possível perda de atualizações downstream.
- **Escopo:** main `997f6ee73db9f4f6cea026e386fed5121edfb69e`, PR head `346277e82e4cd5695d2d6b2d787e18c72ee6c8d6`, `register_host`, gate/scheduler, testes-fonte e issues #6579/#5892/#6808/#5564.
- **Resultado:** o guard evita estender uma lease local viva quando o próprio gate de renovação quer manter o host no mesh. Os quatro testes verificam lease e agendamento, mas não entrega ponta a ponta; a discussão do PR diz que o gate específico ainda precisa ser construído após corrigir a capacidade do gateway na simulação.
- **Riscos:** primeiro hop de renovação não é garantidamente mais perto da chave; a fila comum tem cap 10/30 s, enquanto logs de `freenet-hosted` citados em #5564 mostram 70–85 itens pendentes por tick e 10 tentativas contínuas. O incremento de carga do PR não foi medido isoladamente.
- **Estado upstream:** PR aberto; main consultado ainda mantém chamada incondicional a `ring.subscribe(key)`. Issues #6579, #5892, #6808 e #5564 permanecem abertos.
- **Verificação:** leitura estática; 20 check-runs upstream (16 `success`, 4 `skipped`) consultados, sem execução de teste/build/simulação nesta revisão.
- **Decisão:** manter o achado em aberto até prova ponta a ponta de que o cenário falha no main e passa com o PR, com revisão de capacidade e do percurso keyward. Sem adoção, nota ou mudança arquitetural; matriz N/D e Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** [A00-P184-FREENET-SUBSCRIPTION-LOCAL-HIT-RENEWAL-REVIEW-2026-12-12.md](../analysis/A00-P184-FREENET-SUBSCRIPTION-LOCAL-HIT-RENEWAL-REVIEW-2026-12-12.md).
