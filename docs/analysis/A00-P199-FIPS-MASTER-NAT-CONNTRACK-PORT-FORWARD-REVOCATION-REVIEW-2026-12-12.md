# A00 P199 — estado conntrack após remoção de port-forward no FIPS `master`

Data: 12/12/2026.

## Objetivo e escopo

Verificar o efeito estático de remover uma regra inbound `port_forwards[]` e reiniciar o gateway enquanto ainda existem conexões conntrack estabelecidas. Escopo fixado ao FIPS `master` `f89d36765d0e2acf028aea2e5a82481036c13052` e ao kernel Linux `3f7938b1aec7f06d5b23adca83e4542fcf027001`. Não houve alteração de código upstream nem execução de runtime.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Aplicação da mudança | `port_forwards` é carregado na inicialização e aplicado por `set_port_forwards`, que reconstrói a tabela inteira em batch. A documentação informa que não existe reload em processo; alteração reinicia o serviço. | O fluxo normal de remoção substitui as regras NAT, sem operação de conntrack associada. |
| Cleanup | `NatManager::cleanup` envia deleção da tabela nftables. Os caminhos de rebuild/cleanup examinados não emitem comando ctnetlink para excluir conntracks nem executam `conntrack -D`. | Remover a tabela não é implementado como revogação explícita de estados de conexão. |
| Comportamento Linux | A documentação nftables diz que só o primeiro pacote de uma conexão percorre a chain `nat`; o kernel associa DNAT/SNAT ao estado conntrack e aplica as manipulações gravadas aos pacotes seguintes. | Uma conexão que já tem binding NAT pode continuar usando a tradução anterior depois que a regra deixa de existir, enquanto o conntrack permanece e os hooks aplicáveis continuam instalados. |
| Firewall empacotado | `packaging/common/fips.nft` aceita `ct state established,related` no `forward` antes de incluir as regras drop-in; o DNAT da conexão segue classificado como `ct status dnat`. | Uma regra drop-in posterior para recusar o peer também não é avaliada para pacotes que já chegam como `established`; a ordem atual não corta uma sessão existente. |
| Proteção de mappings de saída | O pool renova `last_referenced` enquanto o snapshot vê sessões para o virtual IP. No restart, a fonte registra que conntrack antigo sobrevive e o allocator mantém endereços com bindings antigos até leituras ausentes suficientes. | Há controles específicos para não reciclar cedo mappings outbound; eles não são um mecanismo de revogação de port-forward. |
| Escopo da contagem | O leitor/pool mantém sessões para o prefixo do virtual-IP pool. Uma conexão inbound port-forward usa como destino original o endereço mesh do gateway e é configurada separadamente da pool. | Não foi encontrada uma contagem/drain do pool para encerrar ou esperar as sessões de um port-forward removido. |

## Resultado e classificação

**Comportamento residual confirmado por leitura estática:** remover uma regra de port-forward impede que novos fluxos usem aquela regra, mas o código não solicita a exclusão dos estados conntrack existentes. O kernel mantém o binding NAT no conntrack e o reaplica ao fluxo; portanto uma sessão estabelecida pode continuar encaminhada até expirar ou ser removida por outra política. A regra do firewall empacotado para `established,related` precede os drop-ins de `forward`, então um drop-in padrão de restrição de origem também não interrompe essa sessão.

O efeito depende de haver uma sessão conntrack ainda viva durante a mudança, dos hooks/firewall e da rota/target permanecerem disponíveis. A leitura não demonstra acesso a novos fluxos após a remoção nem exploração remota. O requisito de revogação imediata não foi especificado; classifico como limite de revogação/operacional a validar com o proprietário do deployment, não como vulnerabilidade confirmada. Se a política exigir corte imediato, o processo de remoção precisa também encerrar os conntracks correspondentes ou aplicar uma regra de filtro anterior ao accept de `established,related`.

Não houve kernel de laboratório, captura de tráfego, build ou testes. Nenhuma nota ou decisão de adoção muda; Gate A00 permanece PENDENTE.

## Fontes fixadas

- [FIPS `nat.rs` — port-forward e rebuild](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nat.rs#L354-L375) · [rebuild e deleção da tabela no cleanup](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nat.rs#L442-L523) · [aplicação do DNAT inbound](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/nat.rs#L758-L799)
- [FIPS `pool.rs` — conntrack anterior sobrevive ao restart](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/pool.rs#L1038-L1065) · [sessões mantêm mapping ativo](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/pool.rs#L1640-L1690) · [bindings que impedem reciclagem](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/pool.rs#L1191-L1217)
- [Design FIPS — port-forward sem reload em processo](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/docs/design/fips-gateway.md#L606-L625)
- [Firewall empacotado — accept de sessões estabelecidas antes de drop-ins](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/packaging/common/fips.nft#L168-L188) · [documentação do caminho drop-in](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/docs/how-to/deploy-gateway.md#L402-L450)
- [Manual nftables — NAT consulta a chain apenas no primeiro pacote](https://netfilter.org/projects/nftables/manpage.html) · [Linux `nf_nat_core.c` — binding no conntrack e manipulação subsequente](https://github.com/torvalds/linux/blob/3f7938b1aec7f06d5b23adca83e4542fcf027001/net/netfilter/nf_nat_core.c#L3441-L3545) · [aplicação da tradução a partir do estado conntrack](https://github.com/torvalds/linux/blob/3f7938b1aec7f06d5b23adca83e4542fcf027001/net/netfilter/nf_nat_core.c#L3594-L3632)
