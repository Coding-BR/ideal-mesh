# A00 P198 — revisão estática dos hooks e chains NAT no FIPS `master`

Data: 12/12/2026.

## Objetivo e escopo

Verificar se as base chains criadas pelo gateway atual do FIPS se ligam a hooks e prioridades coerentes com as operações NAT e de filtro que contêm. Escopo fixado ao FIPS `master` `f89d36765d0e2acf028aea2e5a82481036c13052`, com leitura estática de `gateway/nat.rs`, `config/gateway.rs` e comparação com a documentação nftables consultada. Nenhum código ou kernel foi executado.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Base chains | O gateway constrói tabela `inet` com NAT `prerouting`/`output` em prioridade -100 e `postrouting` em +100; filtro `prerouting` em -300, `forward` e `input` em 0. | Hooks e números correspondem aos estágios documentados para DNAT, SNAT, raw e filtro. A prioridade de `output` é o valor numérico -100. |
| Caminho dos pacotes | Regras de DNAT de mapping são adicionadas a `prerouting` apenas para entrada pela LAN; o DNAT local usa `output`. Port-forward corresponde a TCP/UDP, porta de escuta e entrada `fips0`; o alvo é `SocketAddrV6`. | Os pontos de hook revisados correspondem à distinção entre pacotes recebidos e gerados localmente; o formato do alvo é IPv6 na configuração examinada. |
| Regras de proteção | `raw_prerouting` descarta certos destinos do pool e fontes de mesh forjadas antes de conntrack; `forward` descarta IPv6 de outras interfaces destinado ao TUN quando o estado não é `ESTABLISHED`/`RELATED`. Masquerades LAN→TUN e TUN→LAN são posicionadas em `postrouting`; a masquerade de TUN→LAN é adicionada antes dos SNAT por mapping. | Não foi encontrada inversão de hook ou prioridade no recorte. Isso não prova a política completa de firewall, encaminhamento ou roteamento do host. |
| Política de base chain | A construção examinada não define política explícita para as chains de filtro; as regras instaladas são específicas para os casos acima. | Pela documentação consultada, a política padrão de base chain é `accept`; esse ruleset parcial não deve ser interpretado como firewall de negação geral. |
| Testes-fonte | Há testes-fonte que inspecionam hooks/prioridades NAT, chain output, DNAT/masquerade de port-forward e ordem entre regras. | Cobertura foi lida, mas nenhum teste foi executado nesta revisão. |

## Resultado e limites

**Não foi identificada divergência estática de hook/prioridade no escopo revisado.** Os valores usados correspondem à documentação de base chains nftables consultada. O ponto mais importante para interpretar a superfície: as chains de filtro não declaram `policy drop`; elas adicionam bloqueios pontuais e, segundo a documentação, aceitam por padrão o tráfego não decidido por essas regras.

A existência de outras chains em outros tables, a ordem delas, o forwarding sysctl, rotas, regras efetivas, versão mínima de kernel e o comportamento de tráfego no deployment não foram verificados. Prioridades iguais entre chains distintas podem não ter ordem definida. Não houve build, testes, `nft list`, kernel de laboratório, encaminhamento de pacotes ou captura de tráfego. Nenhuma nota ou decisão de adoção muda; Gate A00 permanece PENDENTE.

## Fontes

- [FIPS `nat.rs` — prioridades e criação das base chains](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nat.rs#L37-L58) · [chains](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nat.rs#L287-L320)
- [FIPS `nat.rs` — composição/reordenação de operações](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nat.rs#L475-L523) · [regras de filtro, NAT e port-forward](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nat.rs#L565-L824)
- [FIPS `config/gateway.rs` — alvo `SocketAddrV6`](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/config/gateway.rs#L181-L189)
- [Testes-fonte para hooks e output NAT](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nat.rs#L2327-L2368) · [regras de port-forward e masquerade LAN](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nat.rs#L2440-L2492)
- [Manual nftables — hooks, tipos, prioridades e política padrão das base chains](https://netfilter.org/projects/nftables/manpage.html)
