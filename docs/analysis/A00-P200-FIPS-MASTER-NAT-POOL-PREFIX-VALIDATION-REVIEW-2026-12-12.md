# A00 P200 — validação do prefixo na API `NatManager` do FIPS `master`

Data: 12/12/2026.

## Objetivo e escopo

Verificar se os limites do prefixo IPv6 aceitos pela pool também são garantidos no construtor público do gerenciador NAT, que usa o prefixo para montar máscaras nftables. Escopo fixado ao FIPS `master` `f89d36765d0e2acf028aea2e5a82481036c13052`. Leitura estática, sem execução de código ou testes.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Entrada do binário | `fips-gateway` chama `pool_total` e `state::start_pool`; só depois extrai `ip_pool.network()` e passa essa tupla a `NatManager::new`. `pool_total` rejeita prefixo `0` e prefixos `>= 128`. | O caminho de configuração suportado valida o prefixo antes de construir o NAT; `/0` não alcança essa chamada no binário. |
| API do NAT | `gateway` e `gateway::nat` são módulos públicos; `NatManager` e `NatManager::new` também são públicos. O construtor aceita diretamente `(Ipv6Addr, u8)` e não verifica o intervalo antes de `rebuild()`. | Uma chamada externa direta não recebe a mesma validação de `/1` a `/127` que a pool impõe. |
| Construção da máscara | `pool_match` calcula `u128::MAX << (128 - prefix.min(128))`. Para `prefix == 0`, o shift é 128, igual à largura de `u128`. A Rust Reference classifica esse shift como overflow; com overflow checks ativos ocorre panic. Sem checks, a documentação de `wrapping_shl` diz que o operador usa a contagem mascarada, então 128 vira 0 e a máscara resultante é `u128::MAX` (`/128`), não `/0`. Prefixos acima de 128 também são limitados por `prefix.min(128)`. | A chamada direta com `/0` pode panicar ou gerar uma máscara `/128`, conforme as overflow checks; `/129` ou superior também é tratado como `/128` por este helper. |

## Resultado e classificação

**Lacuna de validação restrita à API pública:** `NatManager::new` não protege sua própria precondição de prefixo, embora a máscara dependa dela. O caminho do `fips-gateway` não foi afetado nesta leitura, pois valida a pool primeiro. Não há caminho remoto ou configuração suportada identificada que passe `/0` a `NatManager`; o efeito exige chamada local direta à API pública com argumento inválido. Classifico como robustez/contrato de API, sem alteração de nota ou decisão de adoção.

Uma revisão de implementação poderia validar `1..=127` em `NatManager::new` e retornar erro antes de construir o batch; nenhum código upstream foi alterado nesta auditoria. Não houve build, teste, fuzzing ou execução do caminho inválido. Gate A00 permanece PENDENTE.

## Fontes fixadas

- [FIPS `pool.rs` — limites da pool](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/pool.rs#L795-L811) · [construção da rede da pool](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/pool.rs#L914-L927)
- [FIPS `fips-gateway.rs` — validar/inicializar pool antes de `NatManager`](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/bin/fips-gateway.rs#L488-L558)
- [FIPS `gateway/mod.rs` — módulo NAT público](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/mod.rs#L1-L14) · [`NatManager::new` sem validação de prefixo](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nat.rs#L318-L343) · [máscara de prefixo em `pool_match`](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nat.rs#L781-L790)
- [Rust Reference — overflow de operadores inteiros](https://doc.rust-lang.org/reference/expressions/operator-expr.html) · [documentação de `u128::wrapping_shl` e comportamento do operador sem checks](https://doc.rust-lang.org/stable/core/primitive.u128.html#method.wrapping_shl)
