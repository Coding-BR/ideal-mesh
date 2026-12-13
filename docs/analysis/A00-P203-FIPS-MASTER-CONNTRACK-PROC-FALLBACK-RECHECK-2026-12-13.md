# A00 P203 — rechecagem do fallback proc/Netlink no FIPS `master`

Data: 13/12/2026.

## Objetivo e escopo

Revalidar no FIPS `master` o comportamento de fallback registrado em P129 no release `v0.5.3`. O branch consultado permanece em `f89d36765d0e2acf028aea2e5a82481036c13052`. Leitura estática de `SystemConntrack`, `read_conntrack`, do tick da pool e dos testes-fonte correspondentes; sem chamadas de sistema, Netlink, build, testes ou tráfego.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Escolha da fonte | `SystemConntrack::read_by` tenta proc e só tenta Netlink quando o erro proc é `NotFound`. Erro diferente retorna `ConntrackUnreadable` com `netlink: None`. `snapshot_within` usa o mesmo `read_by`, passando a operação escopada de cada reader. | A decisão também vale para os snapshots periódicos: permissão negada ou outro erro proc não aciona o reader Netlink, mesmo que ele pudesse responder. |
| Erro no gateway | `read_conntrack` registra erro e devolve `ConntrackSnapshot::default()`; o aviso informa que todas as mappings passam a ler zero sessões. Não há tentativa alternativa nesse caller. | A indisponibilidade é representada como snapshot sem leitura, sem último snapshot válido e sem fallback após erro proc. |
| Efeito no tick | `VirtualIpPool::tick` consulta `sessions_for` para cada mapping sem condicionar essa contagem a `snapshot.read`; ausência resulta em zero. `last_referenced` só avança com `sessions > 0`; uma mapping Active entra em Draining após TTL e é liberada após grace se não houver recuperação. | Falha sustentada pode parar a renovação por conntrack e levar à remoção NAT depois de TTL + grace. O efeito depende da duração e do estado real do mapping. |
| Recuperação por DNS | `refresh_if_present` só atualiza mapping existente quando ela já foi marcada como `used`. | Uma nova consulta pode renovar mapping usado; sem consulta desse tipo durante a falha, a perda de amostra continua relevante. |
| Startup | `report_conntrack_source` usa `probe_conntrack`; se falha, o startup chama `set_evidence(false)`. O loop de tick ainda é iniciado depois. | Falha proc sem `NotFound` pode desativar a evidência no startup sem primeiro testar Netlink; os ticks posteriores repetem a política de fallback acima. |
| Teste-fonte | Existe `system_conntrack_does_not_fall_back_on_a_proc_error_other_than_not_found`, que usa leitores fake e verifica que Netlink não foi chamado pelo método `read`. | O código documenta essa política como comportamento esperado; o teste-fonte foi lido, não executado, e não reproduz o erro em sistema nem testa o caminho completo de tick. |

## Resultado e classificação

P129 continua aplicável em essência ao branch atual. O reader Netlink novo não é usado como fallback para qualquer falha proc: somente ausência do arquivo (`NotFound`) chama Netlink. Para outro erro local, o probe de startup considera a fonte indisponível e o leitor periódico retorna snapshot vazio. O tick do pool continua usando zero sessões nessa amostra, embora `read` seja falso.

Com erros que durem por TTL + grace e sem consulta DNS renovando uma mapping já usada, uma sessão que ainda esteja ativa pode deixar de manter a mapping e suas regras NAT. Isso é risco condicional de continuidade local, sem gatilho remoto, falha reproduzida ou impacto observado. A implementação inclui teste-fonte que afirma a ausência de fallback como contrato; P203 registra o trade-off observado e não o classifica como defeito novo nem altera nota ou decisão de adoção.

Uma revisão futura pode definir quais erros proc são recuperáveis para uma tentativa Netlink e, separadamente, representar “estado desconhecido” sem tratá-lo como zero sessões. Essa decisão deve preservar o alerta para problemas de permissão e evitar prender mappings indefinidamente quando nenhuma fonte estiver disponível.

## Limites

- P129 cobre o FIPS `v0.5.3`; P203 cobre apenas o snapshot `master` citado e o gateway Linux.
- A disponibilidade real do proc, as permissões, a resposta Netlink e a duração de falhas não foram observadas.
- Sem build, testes, kernel, syscalls, mudança de firewall ou tráfego.
- Gate A00 segue PENDENTE; nenhuma nota, ADR ou decisão de adoção muda.

## Fontes fixadas

- [Seleção proc/Netlink e regra de fallback](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/pool.rs#L391-L459) · [fallback só em `NotFound` no teste-fonte](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/pool.rs#L3675-L3692)
- [`read_conntrack` converte erro em snapshot default](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/bin/fips-gateway.rs#L58-L110) · [probe e `set_evidence(false)` no startup](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/bin/fips-gateway.rs#L170-L212) · [chamada e ramificação do startup](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/bin/fips-gateway.rs#L579-L599)
- [Tick lê contagem, renova atividade e drena/reclama mapping](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/pool.rs#L1519-L1631) · [renovação por DNS só para mapping já usada](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/pool.rs#L1353-L1370)
- [P129 — falha de leitura conntrack no FIPS `v0.5.3`](A00-P129-FIPS-GATEWAY-CONNTRACK-READ-FAILURE-REVIEW-2026-12-12.md)
