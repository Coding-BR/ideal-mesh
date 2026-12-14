# Registro de mudança — feature via dependência opcional (P327)

- **Data:** 14/12/2026.
- **Escopo:** ramo `syn@3.0.10/fold` do metadata Freenet `v0.2.177`/P292 e dependência `bit-vec@0.10.2` fixada no Cargo.lock.
- **Resultado:** P321 metadata lista `bit-vec → borsh → borsh-derive → syn/fold`; a feature `borsh` de `bit-vec` é opcional e não está na feature set do nó. O tree P292 e a árvore de todos os membros sem deduplicação não contêm `borsh`/`borsh-derive`. O archive local `bit-vec` corresponde ao checksum Cargo.lock.
- **Decisão:** explicar somente o delta `syn/fold`; não generalizar aos outros pacotes nem fechar a origem global de `resolved_features`.
- **Verificações:** leitura estática e consultas Cargo offline/locked; `git diff --check` passou. Nenhum build ou teste foi executado.
