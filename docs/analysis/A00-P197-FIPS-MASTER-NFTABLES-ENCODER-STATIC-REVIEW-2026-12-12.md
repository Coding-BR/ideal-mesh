# A00 P197 — revisão estática do serializador nftables no FIPS `master`

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** revisar o serializador nftables próprio introduzido no branch atual do FIPS e comparar campos de objeto, expressões e dados binários com o caminho Linux correspondente.

**Escopo:** FIPS `master`, SHA `f89d36765d0e2acf028aea2e5a82481036c13052`, confirmado por `git ls-remote` durante a revisão. Leitura estática de `gateway/nft/{mod.rs,expr.rs,tests.rs}`, dos chamadores em `gateway/nat.rs` e do código Linux fixado abaixo. Nenhum código upstream foi executado.

**Aceite:** seguir os bytes desde os objetos NAT até o batch enviado, conferir enums/atributos e a ordem de bytes do filtro `ct state`, e resolver a diferença entre o comentário da UAPI e a política efetiva para o tipo de cadeia.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Caminho exercido pelo gateway | `NatManager::encode_batch` cria `nft::Batch`, acrescenta tabela, chains, sets, elementos e regras; rebuild e cleanup passam o resultado a `send_batch`. | O serializador revisado está no caminho atual do NAT Linux, não apenas em código auxiliar. |
| Framing e atributos | `Batch` cria begin/end com `NFNL_SUBSYS_NFTABLES`, enumera mensagens e monta cabeçalhos Netlink; funções de tabela, chain, regra, set e elementos usam os IDs documentados em `nf_tables.h`. Valores `u32` vão por `to_be_bytes`; nests recebem `NLA_F_NESTED`, com rejeição quando o comprimento excede o campo de 16 bits. | Não foi encontrada divergência estática nos IDs, flags, campos de família ou limites de nest examinados. |
| Expressões | `Expr::attrs` codifica meta, cmp, payload, bitwise, lookup, immediate, NAT, masquerade, counter, conntrack e reject. Tipos de protocolo/endereço, registradores, campos e códigos usados nas regras foram comparados aos enums UAPI da revisão. | Não foi encontrada divergência estática no mapeamento de atributos ou nos valores conferidos. |
| Máscara de `ct state` | O gateway cria a máscara `CT_ESTABLISHED | CT_RELATED` com `to_ne_bytes()`. No Linux consultado, `nft_ct_get_eval` grava `state` diretamente em `*dest`; a inicialização da expressão carrega mask/xor por `nft_data_init`, e `nft_bitwise_eval_mask_xor` lê e opera nos registradores como palavras `u32` nativas. | `to_ne_bytes()` corresponde à representação consumida pelo kernel consultado; a hipótese de que fluxos estabelecidos seriam lidos como zero por endianidade não se confirmou. |
| Tipo da chain | A UAPI descreve `NFTA_CHAIN_TYPE` como `NLA_NUL_STRING`, enquanto o encoder envia os bytes de `"nat"`/`"filter"` sem NUL. A política de `nf_tables` no kernel consultado declara esse atributo como `NLA_STRING`; essa validação aceita um atributo sem NUL final. | A diferença entre o comentário da UAPI e a política efetiva não indica rejeição nesse caminho do kernel consultado. Versões de deployment não foram identificadas. |
| Hipótese de ACK local | O socket atual também usa `NETLINK_NETFILTER` e `recv`, sem conferir endereço de origem na aplicação. P166 já delimitou o envio unicast local: no caminho Linux padrão consultado, `NETLINK_NETFILTER` não habilita envio não privilegiado, e o kernel exige `CAP_NET_ADMIN` para enviar a outro port ID. | Não foi demonstrado forjamento por usuário sem privilégios; P197 não reabre a conclusão de P166 nem afirma validação de origem pelo `AckReader`. Kernel, capabilities, namespaces e LSM do deployment continuam desconhecidos. |
| Testes-fonte | `nft/tests.rs` contém vetores de bytes calculados manualmente para expressões/objetos, batch, divisão de lista e rejeição de nest longo; testes em `nat.rs` inspecionam regras geradas, inclusive o predicado conntrack. | Os testes oferecem cobertura estática relevante, mas não foram executados nesta revisão. |

## Resultado e classificação

**Não foi identificado erro de serialização no escopo revisado.** A conferência de `ct state` sustenta o uso de bytes nativos para a máscara porque a implementação do kernel consultado grava e consome o valor como `u32` nativo. A diferença `NLA_NUL_STRING`/`NLA_STRING` foi resolvida pela política efetiva de `nf_tables`, que aceita a forma emitida pelo FIPS nesse snapshot Linux.

Esta conclusão é somente uma revisão estática da construção dos objetos e expressões listados. Ela não comprova que o ruleset completo seja aceito por todos os kernels suportados, nem que o comportamento de tráfego corresponda às intenções dos comentários. Não houve kernel de laboratório, consulta `nft list`, build, testes, fuzzing ou tráfego. Sem alteração de nota ou decisão; Gate A00 permanece PENDENTE.

## Limites e próximos passos

- Restrito ao serializador de objetos/expressões nftables e às verificações de ordem de bytes descritas acima.
- O branch FIPS estava em `f89d36765d0e2acf028aea2e5a82481036c13052`; não houve execução de fonte, scripts, build ou teste.
- A revisão Linux usa o commit `3f7938b1aec7f06d5b23adca83e4542fcf027001`; o kernel, suas configurações e políticas do ambiente de destino não foram especificados.
- Interoperabilidade ainda requer laboratório isolado, ruleset sintético e revisão humana antes da adoção. Nenhum resultado de runtime é inferido dos testes-fonte.
- Sem mudança arquitetural; ADRs e snapshots permanecem inalterados.

## Fontes fixadas

- [FIPS `nat.rs` — encode_batch e envio do rebuild](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nat.rs#L533-L550) · [rebuild](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nat.rs#L896)
- [FIPS `nft/mod.rs` — mensagens, objetos, atributos e helper de nest](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nft/mod.rs#L384-L550)
- [FIPS `nft/expr.rs` — atributos e codificação de expressões](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nft/expr.rs#L345-L418)
- [FIPS `nat.rs` — filtro conntrack e máscara nativa](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nat.rs#L640-L670) · [teste-fonte do predicado](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nat.rs#L2853-L2878)
- [Testes-fonte dos bytes nftables](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nft/tests.rs#L1-L90) · [batch e objetos](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nft/tests.rs#L276-L350) · [divisão e limite de nest](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nft/tests.rs#L455-L510)
- [Linux `nf_tables.h` — atributos de chain](https://github.com/torvalds/linux/blob/3f7938b1aec7f06d5b23adca83e4542fcf027001/include/uapi/linux/netfilter/nf_tables.h#L213-L243)
- [Linux `nf_tables_api.c` — política efetiva `NFTA_CHAIN_TYPE = NLA_STRING`](https://github.com/torvalds/linux/blob/3f7938b1aec7f06d5b23adca83e4542fcf027001/net/netfilter/nf_tables_api.c#L1921-L1936) · [validação de `NLA_STRING`/`NLA_NUL_STRING`](https://github.com/torvalds/linux/blob/3f7938b1aec7f06d5b23adca83e4542fcf027001/lib/nlattr.c#L444-L467)
- [Linux `nft_ct.c` — gravação direta do estado no registrador](https://github.com/torvalds/linux/blob/3f7938b1aec7f06d5b23adca83e4542fcf027001/net/netfilter/nft_ct.c#L45-L68) · [Linux `nft_bitwise.c` — operação nativa e cópia dos dados](https://github.com/torvalds/linux/blob/3f7938b1aec7f06d5b23adca83e4542fcf027001/net/netfilter/nft_bitwise.c#L26-L33) · [inicialização de mask/xor](https://github.com/torvalds/linux/blob/3f7938b1aec7f06d5b23adca83e4542fcf027001/net/netfilter/nft_bitwise.c#L128-L158)
- [P166 — limite de envio unicast local ao `NETLINK_NETFILTER`](A00-P166-FIPS-RUSTABLES-NETLINK-LOCAL-INJECTION-REVIEW-2026-12-12.md)
