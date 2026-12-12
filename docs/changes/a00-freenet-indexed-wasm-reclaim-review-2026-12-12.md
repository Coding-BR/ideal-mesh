# A00 P180 — reclaim de WASM pelo índice persistente no Freenet

- **Data:** 12/12/2026
- **Objetivo:** revisar o PR Freenet #6787, incluído em `v0.2.177`.
- **Escopo:** `ContractStore::remove_contract`, referências por instância, persistência, cache e paridade do runtime de simulação.
- **Resultado:** a remoção agora usa o hash persistido para o ID da instância, protegendo contra `ContractKey` cujo código diverge do índice; o lock compartilhado serializa store/remove entre executores locais; blobs referenciados permanecem, e falhas de unlink preservam a linha válida para retry.
- **Limites:** remoção de hash sob linha própria malformada seguida de erro no scan mantém o risco estreito já registrado em P174; blobs associados a linhas de valor ilegível podem ficar órfãos sem sweep global. Sem caminho remoto demonstrado.
- **Verificação:** leitura estática e leitura de testes-fonte; scripts, build e testes não executados. PR declara checks upstream, não reproduzidos.
- **Decisão:** nenhuma nota muda; matriz N/D e Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** [A00-P180-FREENET-INDEXED-WASM-RECLAIM-REVIEW-2026-12-12.md](../analysis/A00-P180-FREENET-INDEXED-WASM-RECLAIM-REVIEW-2026-12-12.md).
