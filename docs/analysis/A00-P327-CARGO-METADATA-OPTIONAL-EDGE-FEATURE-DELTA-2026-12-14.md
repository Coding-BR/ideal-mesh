# A00 P327 — ramo opcional de metadata e delta de feature

Data: 14/12/2026. **Rastreamento estático de um delta P326 no pin Freenet; sem build, teste, Nextest ou runtime.**

## Objetivo e resultado

P327 rastreia um dos dez deltas restantes entre `cargo tree` e metadata: `syn@3.0.10` tem `fold` em `resolve.nodes[].features` do metadata P321, mas não na lista de features do tree P292/Linux. O ramo de metadata que chega a `syn/fold` passa por `bit-vec → borsh → borsh-derive`; `bit-vec` declara `borsh` como dependência opcional, e esse ramo não aparece no tree da seleção.

## Evidência reproduzível

- **Pin/perfil:** Freenet `v0.2.177`, commit `725d894a545d5c80abed12f53253413d800f336f`, Cargo 1.95.0, alvo `x86_64-unknown-linux-gnu`, flags P292 documentados em P326.
- **Metadata filtrado:** SHA-256 `F8E962C06644423327DB0019AB651DE78BF0C311B85C5187C10EF93D946706CD` (P321).
- **Tree P292:** SHA-256 `E101B7731BD30F83F4B50817CC150F2FCC185DE7542602B5293F57D13A8729BE` (P326). A saída inclui `bit-vec@0.10.2` com `default,std`; não contém `borsh` nem `borsh-derive`, e as ocorrências de `syn@3.0.10` não listam `fold`.
- **Controle sem exclusão:** a árvore de todos os membros, expandida com `--no-dedupe`, também não contém `borsh` nem `borsh-derive`; SHA-256 `EBE0A4772927E716D71D758D6A86EDEFF5D6544B08147CBDD10C0080C69C4390`.
- **Pin do crate:** `Cargo.lock` registra `bit-vec@0.10.2` com checksum `72503AF1E72BE411D74CA45CD6B309878FCB35354E252FC2A3A8BDA3A97082A0`; o archive local tem o mesmo SHA-256.

No `Cargo.toml` normalizado desse archive, a feature `default` de `bit-vec` contém somente `std`; a dependência `borsh` pede a feature `derive`, mas está marcada `optional = true` e `default-features = false`. No metadata filtrado, o nó `bit-vec` tem features `default,std`, mas `deps` ainda inclui `borsh`. O nó `borsh` relata `borsh-derive,derive,std`, `borsh-derive` depende de `syn`, e o nó `syn` contém `fold`. O tree selecionado mostra `proptest → bit-set → bit-vec`, sem o ramo opcional `borsh`.

## Interpretação limitada

Isso explica concretamente o delta `syn/fold` do P326: nesse perfil, a saída de metadata contém a cadeia ligada a uma dependência opcional que a árvore selecionada não ativa. O controle sem exclusão descarta a hipótese de que esse caso decorra apenas de `freenet-ping-types` ser excluído. Não generalizar essa conclusão para os outros 24 deltas originais ou para todos os campos de `resolve`; nove dos dez casos que persistiram em `--target all` ainda não foram atribuídos, e os 15 que desapareceram nessa comparação precisam de classificação própria.

Para o sidecar, manter separados `features` solicitadas, features exibidas pelo tree selecionado e `resolve.nodes[].features` do metadata até fixar a semântica do campo. O tree é evidência da feature set visível na seleção, não recibo de unidades compiladas pelo Nextest. Atribuição restante e validação em host P35 continuam abertas.

## Estado

Somente fontes, Cargo.lock, metadata e saídas de `cargo tree` foram lidos; a imagem/container continuou sem rede e o clone/cache sem escrita. Nenhum código, snapshot, ADR, dependência, build, teste ou runtime foi alterado/executado. P35 e Gate A00 seguem pendentes.
