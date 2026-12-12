# A00 P180 — reclaim do WASM pelo hash registrado no índice Freenet

Data: 12/12/2026.

## Objetivo e escopo

Revisar o [PR #6787](https://github.com/freenet/freenet-core/pull/6787), incluído no Freenet `v0.2.177`, sobre remoção de blobs WASM quando a `ContractKey` recebida não contém o mesmo `code_hash` que o índice associa à instância. A leitura cobre o caminho do armazenamento persistente, lock, contagem de referências, cache, runtime de simulação e testes-fonte relevantes.

O commit do PR `a6963cb705432f51d8ba6b860051d6c15833c698` é ancestral do baseline `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`. Leitura estática; testes, build e scripts não foram executados. A assinatura da tag não foi verificada.

## Comportamento antes e depois

`ContractKey` compara instâncias sem considerar o `code_hash`. Uma chave reconstituída de cache de hosting pode, portanto, identificar a instância A e carregar o hash do código B. Antes, `remove_contract` usava diretamente `key.code_hash()`: podia manter o WASM de A sem linha no índice e excluir B quando nenhuma outra linha apontasse para esse hash.

Agora, `remove_contract` obtém sob o `contract_blob_lock` a entrada persistente de `key.id()`. Se ela contém hash válido, usa esse hash e registra divergência com a chave recebida. O lock compartilhado entre `ContractStore`s baseados no mesmo `ReDb` permanece até a varredura, eventual unlink e remoção da linha, serializando store/remove concorrentes dentro do processo. A decisão de referência usa o índice persistente completo, não um mapa possivelmente incompleto de um executor.

Se outro ID válido ou linha corrompida com hash legível aponta para o mesmo código, o blob e o cache são mantidos. Se nenhuma referência permanece, o cache é invalidado e o `.wasm` é removido antes de apagar a linha da instância; falha de unlink deixa a linha válida para um retry que resolve o mesmo hash. Com linha própria ausente, o chamador continua sendo fallback para recolher um blob que ficou órfão. A implementação em memória da simulação passou a seguir a mesma regra: libera o código associado à instância, não o hash da chave recebida.

## Limites e interação com P174

O caminho de hash válido protege a instância contra uma chave recebida com código divergente e mantém o WASM compartilhado quando outra instância ainda o referencia. A remoção de uma linha desconhecida também é conservadora: se um valor corrompido não permite saber qual código ela referencia, o blob candidato é mantido para evitar quebrar outra instância. Como não há sweep geral que revisite esses órfãos, esse custo de disco permanece conforme registrado em P174.

O limite estreito de P174 também persiste: se a própria linha estiver com valor malformado, o branch remove a linha e o hash em memória antes de chamar `load_all_contract_index`. Se essa varredura falhar por erro ReDb, a remoção retorna erro sem apagar o blob; no retry, não há mais hash indexado e o fallback é o `code_hash` da chave do chamador. Se essa chave carregar hash divergente, o retry pode deixar o blob original órfão ou tentar remover outro blob sem referências. Isso exige corrupção local da linha combinada com falha de leitura do índice; não foi reproduzido e não é um caminho de peer demonstrado. O cenário e o limite de teste já estão registrados em [P174](A00-P174-FREENET-CORRUPTED-INDEX-RECOVERY-REVIEW-2026-12-12.md).

## Testes-fonte e validação

Foram lidos os testes-fonte de chave mista A/B, hash compartilhado entre instâncias, falha de remoção seguida de retry, linha própria malformada, outra linha malformada, arquivo ausente e blob sem referência, além do teste do `InMemoryContractStore`. Eles verificam os resultados de persistência e cache descritos, mas não cobrem erro de leitura completa após remover a própria linha malformada — a interação já apontada em P174. Nenhum teste foi executado neste trabalho.

Fontes fixadas:

- [`remove_contract` e resolução de hash pelo índice](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/contract_store.rs#L657-L812)
- [Lock compartilhado entre stores](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/contract/storages/redb.rs#L742-L758)
- [Leitura tipada da linha e scan ReDb](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/contract/storages/redb.rs#L2082-L2159)
- [Testes de hash divergente, referências compartilhadas e retry](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/contract_store.rs#L1407-L1598) · [linhas malformadas e blobs ausentes](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/contract_store.rs#L1601-L1868)
- [Paridade no runtime de simulação](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/simulation_runtime.rs#L145-L180)
- [PR #6787](https://github.com/freenet/freenet-core/pull/6787)

## Resultado para o Gate A00

A mudança corrige a escolha do blob quando a chave recebida diverge do índice persistente, preserva código que ainda tem referências e mantém a linha válida quando a remoção do arquivo falha. Ela não elimina o cenário estreito P174 envolvendo linha própria malformada seguida de erro de scan. Nenhuma nota muda; matriz N/D e Gate A00 PENDENTE. Arquitetura do Ideal Mesh, ADRs e snapshots inalterados.
