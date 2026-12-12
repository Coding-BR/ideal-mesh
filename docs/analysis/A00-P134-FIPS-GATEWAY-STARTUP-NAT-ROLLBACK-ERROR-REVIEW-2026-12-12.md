# A00 P134 — erro no rollback NAT de inicialização é descartado

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** verificar se o gateway confirma o rollback da tabela nftables quando a inicialização falha depois que o manager NAT já foi criado.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; criação do `NatManager`, instalação de port-forwards, adição da rota, cleanup direto e testes-fonte relacionados. Leitura estática; nenhum gateway, Netlink, regra nftables, serviço, build, teste ou tráfego foi executado.

**Riscos do método:** não foi provocada falha de kernel durante rollback nem inspecionada a tabela após saída. O resultado depende de erro local na chamada de remoção.

**Interfaces e impacto:** setup NAT → port-forwards/rota → cleanup de inicialização → log e código de saída. Sem mudança de protocolo, arquitetura ou fonte upstream.

**Aceite:** rastrear os erros fatais posteriores à criação do NAT, verificar o resultado do cleanup e a existência de retry/diagnóstico, sem inferir estado real do kernel.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Tabela inicial | `NatManager::new` executa `rebuild()` antes de retornar o manager. Depois, `set_port_forwards` pode executar outro rebuild e retornar erro. | Os dois caminhos de rollback revisados começam após uma instância válida do manager ter sido criada. Erro no próprio construtor fica fora deste recorte. |
| Falha de port-forward | Se `set_port_forwards` retorna erro, o binário registra a falha primária, chama `nat_mgr.cleanup()` e descarta seu `Result` com `let _ =`; em seguida sai com código 1. | O processo sinaliza falha de startup, mas o log e o resultado final não distinguem rollback concluído de rollback que também falhou. |
| Falha ao adicionar rota | Se `add_pool_route` retorna erro, o binário também chama `nat_mgr.cleanup()`, ignora o retorno e sai com código 1. Não há tentativa de cleanup adicional nesse branch. | A mesma falta de confirmação se aplica à tabela NAT quando a criação da rota impede a inicialização. O estado da rota não é inferido aqui. |
| Contrato de cleanup | `NatManager::cleanup(self)` envia a remoção da tabela em `Batch::send`, converte falha em `NatError` e retorna `Result<(), NatError>`. O manager é consumido pela chamada. | O método permite distinguir sucesso de erro, mas os dois chamadores de startup descartam essa distinção; não há retry no código desses branches. |
| Cobertura localizada | O teste `failed_port_forward_rebuild_remains_pending` verifica erro do rebuild e estado desejado pendente. A busca por testes do binário não encontrou caso que force erro de `NatManager::cleanup` nos dois branches de startup. | A semântica do rollback de produção e seu diagnóstico não estão cobertos pelos testes-fonte localizados. Nenhum teste foi executado. |

## Resultado e classificação

**O rollback NAT de inicialização não reporta uma falha secundária.** Após erro ao instalar port-forwards ou ao adicionar a rota, o gateway tenta excluir a tabela, mas ignora o resultado retornado pelo cleanup e sai com código 1. Se o kernel também rejeitar a exclusão, a fonte não confirma se a tabela foi removida e o processo não registra especificamente essa segunda falha. Como o manager é consumido, o branch não agenda outra tentativa.

O achado é uma lacuna de confirmação e diagnóstico em um caminho de erro local. Uma tabela residual é possível se a exclusão não for aplicada; não foi observada. O código de saída continua não zero por causa da falha primária de inicialização, e um start posterior pode executar novo rebuild conforme a nota de P127; isso não confirma recuperação automática para todos os estados ou deployments. Não se conclui efeito remoto.

Preservar e registrar separadamente o erro primário e o resultado do rollback, e definir se a falha de remoção exige retry/reconciliação ou intervenção. Cobrir ambos os branches com tabela fake cujo cleanup retorna sucesso e erro, verificando log, exit e estado final simulado.

## Limites e próximos passos

- Restrito aos branches de erro após criação do `NatManager`; não analisa falha dentro do próprio construtor nem o worker NAT durante shutdown normal.
- Sem build, testes, Netlink, daemon, alteração de firewall, tráfego ou inspeção do kernel.
- A possibilidade de tabela residual depende de falha na remoção; persistência após reinício e comportamento de cada supervisor não foram verificados.
- P127 cobre resultado do cleanup pelo `NatDriver` no shutdown; P134 cobre as chamadas diretas de rollback antes de iniciar o worker.
- Matriz N/D, revisão humana, fallback de arquitetura e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [Criação do manager e branches de rollback no startup](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L539-L563)
- [Criação da tabela e aplicação de port-forwards](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L360-L378)
- [Contrato de retorno de `NatManager::cleanup`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L443-L453)
- [Teste-fonte do rebuild falho de port-forward](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L2014-L2029)
- [P127 — resultado do cleanup NAT pelo worker no shutdown](A00-P127-FIPS-GATEWAY-NAT-CLEANUP-TIMEOUT-REVIEW-2026-12-12.md)
