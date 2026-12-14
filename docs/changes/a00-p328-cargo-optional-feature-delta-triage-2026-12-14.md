# Registro de mudança — triagem de features opcionais Cargo (P328)

- **Data:** 14/12/2026.
- **Escopo:** deltas residuais P326 no Freenet `v0.2.177`, Cargo 1.95.0, com manifests travados por Cargo.lock.
- **Resultado:** `ring/std` se liga à dependência opcional `hickory-proto → ring`; `tinyvec/grab_spare_slice`, à dependência opcional `bs58 → tinyvec`. P327 já atribuiu `syn/fold` ao ramo opcional `bit-vec → borsh`. `serde_with` traz caminhos fracos para `serde_json/alloc` e `time/serde-well-known`, ainda candidatos, sem causa completa estabelecida.
- **Decisão:** manter features da árvore e features de metadata como proveniências separadas; `base64ct`, `portable-atomic` e `rustc-demangle` continuam sem atribuição completa, e os caminhos fracos ainda são candidatos.
- **Verificações:** leitura estática de manifests/checksums e consultas Cargo offline/locked; `git diff --check` passou. Nenhum build/teste foi executado.
