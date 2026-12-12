# A00 P140 — admissão de providers no store Kademlia

- **Data:** 12/12/2026
- **Objetivo e escopo:** revisar estaticamente cotas e expiração de `ProviderRecord` no `MemoryStore` de Kademlia do rust-libp2p `v0.57.1`, commit `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`.
- **Mudança:** registrada a diferença entre o campo `max_provided_keys` documentado para registros locais e o contador que inclui chaves remotas; a limpeza lazy de entradas remotas expiradas; a aceitação sem inserção quando uma lista por chave está cheia; e o limite exclusivo de `max_value_bytes`.
- **Por quê:** detalhar limites de admissão e disponibilidade da DHT no baseline de transporte antes de qualquer decisão A00.
- **Riscos/interfaces:** preenchimento remoto pode bloquear novos anúncios locais e manter capacidade ocupada após o TTL nominal; lista cheia pode fazer `start_providing` prosseguir sem registrar o nó local para republicação. Efeitos condicionais ao uso do `MemoryStore` e não reproduzidos.
- **Verificação:** checkout upstream detached e limpo no SHA declarado; leitura de implementação e testes-fonte em `protocols/kad`. Sem build, execução de testes, tráfego ou alteração upstream. `git diff --check` aplicado ao repositório Ideal Mesh.
- **Critérios de aceite:** rastrear configuração padrão, inserção remota e local, limpeza de expirados, semântica da saturação, documentação/testes-fonte e implicações para o perfil Ideal Mesh.
- **Decisão:** não selecionar nem integrar Kademlia. Se usado em protótipo futuro, validar entradas remotas, separar cotas local/remota, varrer expirados e verificar inserção local antes de anunciar.
- **Arquivos/índices:** relatório P140, README, CHANGELOG, `docs/audit/MATRIZ.md`, inventário de candidatos, ETAPA-00, ficha rust-libp2p e prontidão P23.
- **Arquitetura e snapshots:** sem mudança de arquitetura, ADR ou snapshot; nenhum código/dependência upstream foi integrado. Gate A00 e pontuações permanecem pendentes/N/D.
