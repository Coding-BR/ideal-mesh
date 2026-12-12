# A00 P174 — revisão de recuperação de índices corrompidos

- **Data:** 12/12/2026
- **Objetivo:** revisar o PR Freenet #6812 na v0.2.177.
- **Escopo:** loaders ReDb de índices de contratos/delegates, inicialização, reclaim de WASM e identificação de delegates registrados no sweep de snapshots; fonte 725d894a545d5c80abed12f53253413d800f336f.
- **Resultado:** os loaders agora isolam linhas cujo key/value tem tamanho inválido, mantêm essas linhas na tabela e carregam as demais. A remoção consulta o índice persistente: hash conhecido em chave ruim conta como referência; valor desconhecido mantém o blob. O sweep usa a identidade extraível de chave delegate de 64 bytes para preservar a classificação de registrado.
- **Limites:** recuperação cobre formato de linhas, não erro estrutural/de I/O na iteração. Blob mantido por valor desconhecido não recebe reclaim automático quando a linha é corrigida/removida mais tarde. Keys corrompidas são copiadas integralmente e até 16 são hex-serializadas no warning, sem limite em bytes. No branch da própria linha malformada, erro posterior do scan ocorre depois de apagar linha e hash em memória; retry passa a depender do ContractKey do chamador. Essa combinação não foi testada nem reproduzida.
- **Verificação:** leitura estática de código e testes-fonte selecionados; nada foi executado. O PR declara fmt/clippy, 2.960 testes de biblioteca e 18 testes de simulação de GET de revisão anterior; nenhum foi executado aqui. Tag sem assinatura verificável.
- **Decisão:** nenhuma nota/dependência muda; matriz N/D e Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** [A00-P174-FREENET-CORRUPTED-INDEX-RECOVERY-REVIEW-2026-12-12.md](../analysis/A00-P174-FREENET-CORRUPTED-INDEX-RECOVERY-REVIEW-2026-12-12.md).
