# A00 P121 — cleanup de proxy NDP no gateway Linux do FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** seguir a criação/remoção de entradas proxy NDP do evento de pool até o cleanup do gateway e verificar se erros locais deixam estado de rede fora do controle do processo.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; `src/gateway/net.rs`, emissão de `MappingRemoved` em `src/gateway/pool.rs`, consumo/log em `src/bin/fips-gateway.rs` e testes-fonte de `gateway/net.rs`. Linux. Leitura estática; nenhum comando `ip`, mudança de rota ou tráfego foi executado.

**Riscos do método:** o resultado do `ip` e a permanência de uma entrada após erro não foram observados em runtime. A consequência depende de falha local do processo `ip`/Netlink que não remova a entrada. Não se atribui origem remota à falha.

**Interfaces e impacto:** `ip -6 neigh add/del proxy`, estado `NetSetup::proxy_entries`, eventos do pool, worker NAT e cleanup no shutdown. Sem mudança de protocolo, arquitetura ou fonte upstream.

**Aceite:** distinguir ausência já confirmada de erro de remoção; acompanhar tracking em memória até o shutdown; verificar se há retry fora do método; limitar a conclusão a estado residual de NDP.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Criação e ownership | Após `ip -6 neigh add proxy` ter sucesso, `add_proxy_ndp` registra o endereço em `proxy_entries`. Se `ip` responde “File exists”, retorna `Ok(())` sem registrar o endereço. | Entradas criadas com sucesso por esta instância ficam rastreadas. Uma entrada residual ou externa preexistente não é assumida pela instância atual. |
| Remoção e resultado | `remove_proxy_ndp` aguarda `ip -6 neigh del proxy`; antes de testar `output.status.success()`, remove o endereço de `proxy_entries`. Depois retorna `Err` para qualquer falha diferente de “No such file”. Erro ao iniciar o subprocesso retorna antes do `retain`. | Se o subprocesso termina com falha que não removeu a entrada, a função retorna erro mas já descartou a única referência de cleanup desta instância. Falha de spawn não perde essa referência. |
| Call path de runtime | `pool.tick` remove o mapping expirado da tabela `mappings` e emite `MappingRemoved`. O loop do gateway consome esse evento, envia `NatCommand::Remove`, chama `remove_proxy_ndp` uma vez e encaminha o resultado a `report_proxy_ndp`. A função de relatório apenas emite logs; `NdpLog` agrupa mensagens repetidas e não agenda retry. | Não há retry da remoção NDP no call path revisto depois do evento consumido. O evento do pool não volta a ser produzido para o mapping já removido. |
| Cleanup no shutdown | `NetSetup::cleanup` clona somente `proxy_entries` e tenta remover cada item. Depois registra falhas. Um endereço removido do vetor por uma tentativa anterior falha não está nessa lista quando o shutdown chega. | Uma falha em runtime pode fazer a entrada escapar também da tentativa final de cleanup. A implementação não consulta/reconcilia a tabela de proxies do kernel. |
| Estado Linux | O comando usado cria/remove um objeto proxy na tabela de vizinhos Linux; a documentação do `ip neigh` descreve proxy como entrada pela qual o host atua em nome do vizinho e oferece remoção administrativa. | Uma remoção que falhe sem apagar o objeto pode deixar anúncio proxy residual associado ao IP virtual. Efeito é condicionado ao estado real do kernel; nenhum objeto foi observado. |
| Testes-fonte | `gateway/net.rs` testa o latch de logging de `NdpLog`; não há teste de executor `ip`, falha de `remove_proxy_ndp`, preservação de `proxy_entries` ou retry de cleanup. Foram somente lidos. | O caso de erro de remoção não tem cobertura visível no módulo. Nenhum teste foi executado. |

## Resultado e classificação

**Perda de tracking após falha de remoção proxy NDP.** Para uma falha de `ip neigh del` que deixa o objeto proxy presente, `remove_proxy_ndp` apaga primeiro o endereço da lista local e só depois retorna erro. O pool emite o evento de remoção uma vez; o gateway apenas registra o resultado e não agenda nova tentativa. No shutdown, `cleanup()` percorre a lista já esvaziada para esse endereço. O kernel pode então continuar a anunciar o endereço virtual via proxy NDP depois de o gateway ter perdido o mapping correspondente.

O efeito observado estaticamente é uma possível entrada NDP residual e fora do tracking da instância. Não foi demonstrado tráfego interceptado, bypass da tabela NAT, persistência após reinício do host ou acionamento remoto. A condição requer falha local de remoção que preserve o objeto. Para a correção, remover o endereço do tracking somente após sucesso ou ausência confirmada; manter uma tarefa/reconciliação explícita para falhas, sem apagar automaticamente entradas preexistentes cujo ownership não foi estabelecido.

## Limites e próximos passos

- Restrito ao cleanup proxy NDP Linux do SHA indicado; a rota local e as demais regras NAT não foram reavaliadas.
- Sem build, testes, execução de `ip`, inspeção da tabela de vizinhos, processo gateway ou tráfego.
- Separar ownership de entradas preexistentes e criadas pela instância; preservar tracking diante de erro de remoção; cobrir falha e retry com executor de comando substituível.
- Matriz N/D, revisão humana, fallback e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [Estado, add/del e cleanup em `gateway/net.rs`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/net.rs#L41-L193)
- [Emissão do evento `MappingRemoved`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/pool.rs#L1540-L1555)
- [Consumo do evento e chamada de `remove_proxy_ndp`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L743-L765)
- [Log do resultado sem retry](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L110-L136)
- [Cleanup final do gateway](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L798-L840)
- [Teste-fonte de `NdpLog`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/net.rs#L237-L289)
- [Linux man-pages: entradas proxy em `ip neigh`](https://man7.org/linux/man-pages/man8/ip-neighbour.8.html)
- [P120 — revisão da crate `tun` Linux fixada](A00-P120-FIPS-TUN-CRATE-LINUX-REVIEW-2026-12-12.md)
