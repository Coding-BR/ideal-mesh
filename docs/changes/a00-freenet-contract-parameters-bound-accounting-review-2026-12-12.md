# A00 P171 — revisão de limites e accounting de parâmetros de contratos

- **Data:** 12/12/2026
- **Objetivo:** revisar o PR Freenet #6816 na release v0.2.177.
- **Escopo:** limite por instância, exceção para conteúdo armazenado, ingressos client/peer, persistência, tracker de disco, hosting cache e restauração; fonte fixada em 725d894a545d5c80abed12f53253413d800f336f.
- **Resultado:** parâmetros de contratos novos acima de 256 KiB são recusados; conteúdo existente pode continuar no fluxo normal quando a posse é reconhecida pela chave derivada. Tamanho de parâmetro passa a compor tracker DiskBytes, custo de hosting e offers de trânsito.
- **Limites:** agregação não bloqueia antes da seed; erro ao ler tamanhos no restore vira mapa vazio e subconta temporariamente parâmetros. Relay streaming checa após montagem/encaminhamento; peers antigos seguem sem o limite. Build SQLite-only não foi coberto por gate segundo o PR.
- **Verificação:** leitura estática de código e testes-fonte seletivos, não executados. PR declara 11.539 testes, fmt e clippy aprovados; sem build/teste independente, benchmark ou tráfego misto.
- **Decisão:** nenhuma nota ou dependência muda; matriz N/D e Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** docs/analysis/A00-P171-FREENET-CONTRACT-PARAMETERS-BOUND-ACCOUNTING-REVIEW-2026-12-12.md.
