# A00 P170 — revisão da quota local de segredos por delegate

- **Data:** 12/12/2026
- **Objetivo:** revisar o PR Freenet #6819 na release v0.2.177.
- **Escopo:** cobrança Local por delegate, admissão de set_secret, reclaim de snapshots, contadores, limites e caminhos de importação/restauração/migração; fonte fixada em 725d894a545d5c80abed12f53253413d800f336f.
- **Resultado:** 64 MiB por delegate por padrão, em unidades de 4 KiB por arquivo; crescimento guest no escopo Local é recusado depois do reclaim possível de snapshots antigos. Não é quota node-wide e caminhos internos de preservação podem excedê-la.
- **Limites:** reclaim anterior à persistência não é revertido se a escrita falhar; quota incremental depende do executor serial e de invalidação em outras mutações. Limites de 1 KiB por key/16 MiB por value afetam compatibilidade; existe caso legado restritivo por interpretação do byte marcador. Texto CLI diz “nada é removido”, embora snapshots antigos possam ser apagados.
- **Verificação:** leitura estática de código e testes-fonte, não executados. PR declara 11.634 testes aprovados; sem build, benchmark ou medição de filesystem.
- **Decisão:** nenhuma nota ou dependência muda; matriz N/D e Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** docs/analysis/A00-P170-FREENET-LOCAL-DELEGATE-SECRET-QUOTA-REVIEW-2026-12-12.md.
