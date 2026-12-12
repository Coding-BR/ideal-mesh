# A00 P130 — custo do snapshot conntrack cresce com a tabela do namespace

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** verificar se a coleta periódica de conntrack tem limite local de volume ou custo compatível com o teto de mappings do gateway.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; leitura proc/Netlink, parser e integração no tick Linux. Leitura estática; nenhum daemon, kernel, Netlink, build, teste, benchmark ou tráfego foi executado.

**Riscos do método:** não foram medidos bytes da tabela, tempo de leitura, heap, latência do tick ou valores de `nf_conntrack_max` em deployment. A tabela tem um teto definido pelo kernel/operador, que não foi inspecionado.

**Interfaces e impacto:** tabela conntrack do namespace → snapshot na task blocking → espera do tick → atualizações e eventos do pool. O recorte não altera protocolo, arquitetura ou fonte upstream.

**Aceite:** determinar se a coleta é filtrada para os VIPs do pool, se há teto de volume/duração próprio e qual parte do runtime aguarda a coleta.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Frequência e execução | A task do gateway tenta ler a tabela a cada 10 s. `read_conntrack` usa `spawn_blocking`, e o tick aguarda seu resultado antes de adquirir o lock do pool e atualizar sessões. | A leitura não executa no thread current-thread do resolver DNS, mas mantém o tick pendente até o snapshot terminar. |
| Fonte proc | `ProcConntrack::snapshot` chama `read_to_string` em `/proc/net/nf_conntrack`, materializando o conteúdo integral antes de `parse_conntrack`. O parser percorre cada linha e armazena sessões/bindings por endereço IPv6; não recebe a lista de VIPs do pool para filtrar durante a leitura. | CPU acompanha todas as linhas do arquivo; a string temporária acompanha o tamanho do conteúdo e os mapas acompanham destinos/bindings IPv6 distintos. Entradas IPv4 também são percorridas, embora não virem estado IPv6. |
| Fonte Netlink | O pedido é um dump `NLM_F_DUMP` para a família IPv6 do namespace. O loop recebe e conta mensagens até `Done`; o timeout de socket é 2 s por recepção, sem deadline total, máximo de mensagens ou filtro por prefixo/VIP. | Um dump extenso pode consumir tempo e acumular mapas por toda a tabela IPv6, mesmo que o pool tenha poucos endereços. |
| Limite do pool | `MAPPING_CEILING=1000` limita mappings ativos do gateway e o rate limit limita novos nomes; esses limites não controlam o total de fluxos conntrack no namespace nem os bytes lidos. | O teto de mappings não é um teto de volume para o snapshot. O limite restante depende do kernel e da configuração do operador. |
| Cobertura | Testes-fonte exercitam linhas e mensagens sintéticas do parser, inclusive múltiplas mensagens num buffer. Não foi encontrado limite de cardinalidade, bytes, duração total ou teste de carga para a leitura integral. | A correção de parsing em amostras pequenas não prova custo sob uma tabela grande. Nenhum teste ou benchmark foi executado. |

## Resultado e classificação

**Cada tick processa a tabela conntrack completa disponível no namespace.** No caminho proc, a leitura materializa a tabela em uma `String` e então constrói o snapshot; no caminho Netlink, pede um dump IPv6 integral e mantém contagens/bindings até a mensagem `Done`. O gateway só precisa consultar seus próprios VIPs no tick, mas o leitor não limita a coleta a esses endereços.

Em host com tabela grande, a CPU de leitura/parsing cresce com as entradas examinadas, e a memória temporária inclui o texto proc completo mais os mapas do snapshot. A operação ocorre fora do thread do resolver, então não se conclui bloqueio direto das queries DNS; porém o tick do pool fica esperando. O teto `MAPPING_CEILING` não restringe essa carga. `nf_conntrack_max` do kernel pode fornecer um teto externo, mas seu valor, a carga máxima e o comportamento sob pressão não foram medidos. Não se afirma saturação, OOM ou indisponibilidade observada.

Avaliar filtro por prefixo/endereço do pool antes de armazenar dados e um orçamento explícito de duração/entradas/bytes que represente snapshot incompleto como “desconhecido”, em vez de vazio. Medir tempo e pico de heap em tabela representativa e alta; preservar comportamento de pinning do P129 em caso de orçamento excedido.

## Limites e próximos passos

- Restrito ao leitor conntrack Linux e sua integração no gateway no SHA fixado.
- Sem build, testes, benchmark, daemon, alteração de kernel/firewall, Netlink ou tráfego.
- A cardinalidade real e o teto externo `nf_conntrack_max` não foram observados.
- P129 trata a semântica após erro de leitura; este recorte cobre o custo do caminho de leitura bem-sucedido.
- Matriz N/D, revisão humana, fallback de arquitetura e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [Leitura integral de proc](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/pool.rs#L248-L257)
- [Snapshot e mapas por endereço](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/pool.rs#L168-L208)
- [Parser percorre todas as linhas e registra endereços](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/pool.rs#L406-L436)
- [Dump Netlink IPv6 e loop até `Done`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/conntrack.rs#L25-L90)
- [Ceiling e rate limit de mappings](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/pool.rs#L17-L23)
- [Leitura blocking esperada pelo tick periódico](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L72-L87)
- [Tick do pool a cada 10 s](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L662-L695)
- [Testes-fonte do parser proc](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/pool.rs#L3615-L3665)
- [Teste-fonte de mensagens Netlink](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/conntrack.rs#L279-L295)
