# A00 P166 — limite de confiança da resposta Netlink em rustables/FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

Objetivo: determinar se a resposta lida pelo parser de rustables no cleanup do gateway FIPS pode ser controlada por peer da malha ou por outro processo local, e quais verificações de origem precedem os casts inseguros já registrados em P57.

Escopo: FIPS v0.5.3 no commit f4a5b4a8e61e340e6be7551608109a5c399f8353 e rustables 0.8.8, checksum 9dcec6ec717f4e94e85d1a576e9ed696d933f4a89aff3d33d8363703ac97bc7d, fonte VCS 81e36090615defa5832847dcc54c63c008bc5c2e. Leitura estática dos call sites de cleanup, batch.rs, query.rs, parser.rs e testes de serialização do pacote. O código Linux atual foi consultado para identificar a autorização padrão de envio unicast; o repositório FIPS não fixa a versão do kernel do deployment.

Riscos do método: a análise não observou capabilities, namespaces, políticas LSM, configuração do kernel ou IDs reais de sockets. A referência ao código Linux master não prova que todos os kernels suportados pelo deployment tenham a mesma configuração. Nenhum socket, regra de firewall ou binário foi executado.

Interfaces e impacto: resposta do socket AF_NETLINK/NETLINK_NETFILTER privado criado por Batch::send durante cleanup NAT. Nenhuma interface ou requisito Ideal Mesh foi alterado.

Aceite: rastrear o caminho da mensagem, separar peer remoto de processo local, identificar a checagem do kernel para unicast e limitar a conclusão ao parser alcançado.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Origem no FIPS | NatManager::cleanup cria um Batch, agenda a remoção da tabela e chama Batch::send. O rebuild normal finaliza o buffer e usa o socket próprio analisado em P110. | O parser de rustables fica no cleanup local do gateway; não foi encontrado caminho de dados de peer para esse buffer de resposta. |
| Recepção e verificação | Batch::send cria socket NETLINK_NETFILTER, faz bind local e chama recv_and_process. query.rs recebe com socket::recv e passa os bytes a parse_nlmsg; não obtém endereço do remetente. O código de query não compara nlmsg_pid. | O parser não autentica a origem no nível da aplicação. Isso, isoladamente, não significa que qualquer usuário local possa enviar ao socket. |
| Sequência | Para o cleanup, o limite é max_seq. query.rs testa nlmsg_seq >= max_seq depois de parse_nlmsg; não exige igualdade com uma sequência de resposta nem usa a sequência para rejeitar a mensagem antes de parsear. A variante NLMSG_DONE retorna Ok antes desse limite; nenhuma dessas rotas valida o remetente. | A sequência encerra o loop, mas não autentica nem protege o parser contra uma mensagem que já chegou. |
| Escopo dos casts alcançados | parse_nlmsg carrega nlmsghdr e, conforme o tipo, nlmsgerr ou nfgenmsg por dereference de ponteiros derivados de slices. Batch::send passa cb=None; portanto esse caminho não desserializa atributos nftables por meio do callback. | Uma mensagem unicast local que passe pelo parser alcança os casts de cabeçalho relevantes a P57. Esta rota não alcança por si só o parser profundo de nlattr usado pelos callbacks de listagem. |
| Autorização Linux de unicast | No código Linux consultado, nfnetlink cria o socket kernel NETLINK_NETFILTER com groups/input/bind/unbind, sem definir flags; __netlink_kernel_create copia cfg.flags para a tabela do protocolo. netlink_sendmsg exige netlink_allowed para destino com port ID ou grupo não zero; netlink_allowed aceita a flag NONROOT_SEND ou CAP_NET_ADMIN no user namespace associado ao network namespace do socket remetente. | Na configuração padrão representada por essas fontes, flags fica zero e um processo sem CAP_NET_ADMIN não pode fazer unicast diretamente ao port ID de outro socket NETLINK_NETFILTER. |
| Entrega no socket | netlink_sendmsg encaminha o port ID à rotina unicast, que busca um socket userspace pelo protocolo, port ID e network namespace e enfileira a mensagem para esse socket. | Processo com a capacidade exigida, no mesmo network namespace e conhecendo o port ID do cleanup, tem caminho estático de entrega até o receiver. Não foi exercitado. |
| Testes da dependência | Os testes de Batch examinados verificam a serialização de lotes vazios e com objetos. Não exercitam remetente local, validação de origem ou resposta forjada. | A suíte lida não fecha essa hipótese de reachability; não foram executados testes. |

## Resultado e classificação

**Entrada do parser limitada a processo local com privilégio de rede na configuração Linux padrão consultada; sem exploração, UB ou falha reproduzida.** A rede FIPS não fornece um caminho remoto demonstrado até o parser de resposta Netlink. Um processo separado pode endereçar o socket do cleanup por unicast somente se estiver no mesmo network namespace, satisfizer a checagem CAP_NET_ADMIN do kernel, identificar o port ID e acertar a janela em que o socket do cleanup está aberto aguardando resposta. Esse processo já tem autoridade administrativa de rede nesse namespace e pode enviar operações de firewall ao kernel pelo próprio NETLINK_NETFILTER; o cenário não demonstra elevação de privilégio.

Uma mensagem forjada que alcance recv_and_process é analisada antes da comparação de sequência, e o receiver não valida a origem. Isso torna localmente alcançáveis os casts de nlmsghdr e, para os tipos correspondentes, de nlmsgerr/nfgenmsg. A condição de alinhamento de P57 continua dependente do endereço efetivo do Vec e não foi medida. Também não foi demonstrado que bytes malformados causem crash, corrupção ou efeito explorável.

O escopo é menor que o parser Netlink completo: no cleanup, Batch::send informa callback ausente; mensagens nftables recebidas não passam por desserialização de atributos nesse caminho. P57 permanece uma observação de soundness/alinhamento estático e não ganha classificação remota com este seguimento. P112 e P148 seguem independentes.

## Limites e próximos passos

- Revisão estática dos pins e call sites registrados; nenhuma fonte upstream foi alterada ou executada.
- Sem build, testes, Miri, UBSan, fuzzing, syscall, injeção Netlink ou alteração de firewall.
- Versão de kernel, capability set, user/network namespaces, LSM, exposição de /proc/net/netlink e deployment FIPS não foram verificados.
- Uma validação dinâmica futura deve usar network namespace descartável, regras sintéticas e um harness revisado; testar somente após confirmar o kernel-alvo e a necessidade da hipótese.
- Matriz A00 segue N/D, revisão humana pendente e gate A00 PENDENTE.
- Sem mudança arquitetural; ADRs e snapshots permanecem inalterados.

## Fontes fixadas

- [Cleanup FIPS e chamada a Batch::send](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/nat.rs#L443-L449)
- [Batch::send no rustables fixado](https://gitlab.com/rustwall/rustables/-/blob/81e36090615defa5832847dcc54c63c008bc5c2e/rustables/src/batch.rs#L87-L113)
- [Recepção e sequência em query.rs](https://gitlab.com/rustwall/rustables/-/blob/81e36090615defa5832847dcc54c63c008bc5c2e/rustables/src/query.rs#L17-L75)
- [Parser de cabeçalhos em parser.rs](https://gitlab.com/rustwall/rustables/-/blob/81e36090615defa5832847dcc54c63c008bc5c2e/rustables/src/parser.rs#L20-L105)
- [Configuração NETLINK_NETFILTER no Linux](https://github.com/torvalds/linux/blob/master/net/netfilter/nfnetlink.c#L722-L735)
- [Cópia de cfg.flags e permissão de unicast no Linux](https://github.com/torvalds/linux/blob/master/net/netlink/af_netlink.c#L850-L854) · [criação do socket kernel](https://github.com/torvalds/linux/blob/master/net/netlink/af_netlink.c#L1916-L1966) · [checagem no sendmsg](https://github.com/torvalds/linux/blob/master/net/netlink/af_netlink.c#L1761-L1773)
- [Entrega unicast por protocolo, namespace e port ID](https://github.com/torvalds/linux/blob/master/net/netlink/af_netlink.c#L1091-L1098) · [rotina unicast](https://github.com/torvalds/linux/blob/master/net/netlink/af_netlink.c#L1272-L1304)
- [P57 — casts/alinhamento](A00-P57-FIPS-RUSTABLES-NETLINK-ALIGNMENT-REVIEW-2026-12-11.md) · [P112 — ciclo de vida do Batch](A00-P112-FIPS-RUSTABLES-BATCH-LIFETIME-REVIEW-2026-12-12.md) · [P148 — soundness no descarte](A00-P148-FIPS-RUSTABLES-BATCH-DROP-SOUNDNESS-QUALIFICATION-2026-12-12.md) · [P110 — socket próprio do gateway](A00-P110-FIPS-GATEWAY-NETLINK-SOCKET-REVIEW-2026-12-12.md)