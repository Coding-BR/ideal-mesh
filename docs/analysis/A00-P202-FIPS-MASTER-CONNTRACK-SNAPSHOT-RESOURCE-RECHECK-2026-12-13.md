# A00 P202 — rechecagem do custo do snapshot conntrack no FIPS `master`

Data: 13/12/2026.

## Objetivo e escopo

Reavaliar P130 no FIPS `master`, cujo `HEAD` remoto permanece em `f89d36765d0e2acf028aea2e5a82481036c13052`. O recorte verifica se o leitor atual limita a coleta ao prefixo IPv6 da pool durante o probe de startup e nas leituras seguintes. Leitura estática dos call sites de `fips-gateway`, `SystemConntrack`, `ProcConntrack` e `NetlinkConntrack`; sem build, testes, kernel, Netlink ou medição.

## Evidências

| Caminho | Evidência estática | Conclusão limitada |
|---|---|---|
| Probe de startup | `report_conntrack_source` chama `probe_conntrack`. Esse helper usa `SystemConntrack::read`, que escolhe a fonte por `snapshot()` e devolve `(source, snapshot)`; o probe descarta o snapshot e conserva apenas a fonte. | A checagem de disponibilidade materializa um snapshot inteiro sem prefixo, mesmo que só precise informar qual fonte respondeu. |
| Fonte proc | `ProcConntrack::snapshot` lê `/proc/net/nf_conntrack` inteiro com `read_to_string` e parseia para um snapshot sem escopo. O método `snapshot_within` usa `read_within`, que também lê o arquivo inteiro em uma `String`, embora mantenha no snapshot apenas endereços do prefixo. | No probe há texto temporário para todo o arquivo e mapas para os destinos/bindings IPv6 encontrados; em cada tick proc, o buffer de texto ainda acompanha o tamanho integral do arquivo. O prefixo reduz os mapas retidos, mas não limita o buffer de entrada nem o percurso das linhas. |
| Fonte Netlink | `NetlinkConntrack::snapshot` chama `dump_into(empty_read())`; `snapshot_within` chama `dump_into(empty_within(...))`. O request pede dump IPv6 e o loop recebe mensagens até `Done`; o filtro de prefixo é aplicado ao guardar dados no snapshot. | No probe o snapshot pode reter a tabela IPv6 inteira antes de ser descartado. Nos ticks, o snapshot agregado fica restrito ao prefixo, mas ainda se percorre todo o dump IPv6; não há filtro kernel por VIP no request. |
| Cardinalidade do escopo | `Scope::contains` decide por pertencimento ao prefixo; `ConntrackSnapshot` não recebe a lista de mappings vivos. `MAPPING_CEILING=1000` limita mappings da pool, não diretamente as chaves do snapshot. | Mesmo nos ticks, o prefixo não é um orçamento numérico de entradas: qualquer endereço conntrack dentro dele pode ser mantido. O teto de mappings não prova teto correspondente para os mapas. |
| Chamadas após o probe | `read_conntrack` recebe o prefixo da pool e chama `SystemConntrack::snapshot_within`; no startup, após o probe, e no tick periódico esse caminho mantém snapshots com escopo. | O custo do snapshot integral materializado no probe é transitório e adicional. A coleta periódica segue proporcional à tabela para leitura/parsing, com alocação integral de texto no caminho proc. |

## Resultado e classificação

O código atual diminui o estado agregado guardado pelos snapshots posteriores ao probe quando usa `snapshot_within`, mas não torna a coleta limitada ao tamanho da pool. O probe de startup chama `read()` e constrói um snapshot sem prefixo apenas para retornar a fonte. Assim, o leitor proc pode materializar temporariamente o conteúdo textual integral do arquivo e os mapas dos destinos/bindings IPv6 encontrados; o leitor Netlink pode materializar o estado IPv6 da tabela antes de descartá-lo. O caminho proc também aloca o conteúdo integral do arquivo em cada leitura escopada. No caminho Netlink escopado, as mensagens ainda são percorridas até o fim do dump IPv6. Além disso, o snapshot retém qualquer endereço do prefixo, sem whitelist das mappings ativas, então `MAPPING_CEILING` não é um limite de cardinalidade comprovado para esses mapas.

Isso deixa risco condicional de pico de heap no startup e de CPU/heap transitório em hosts com tabela conntrack grande. O tamanho real, o pico de memória, o tempo de leitura e eventual efeito em inicialização ou tick não foram medidos. Não há demonstração de OOM, travamento ou gatilho remoto; os limites de conntrack do kernel e a carga de deployment permanecem externos a este recorte.

Recomendação para revisão posterior: separar a sondagem de disponibilidade da construção do snapshot, e manter a leitura incremental/escopada do proc sem carregar todo o arquivo quando possível. Para Netlink, considerar um orçamento explícito de tempo/volume e uma semântica de amostra incompleta que não seja confundida com snapshot vazio. Isso é recomendação de auditoria, não alteração upstream ou aprovação de adoção.

## Limites

- O FIPS `master` foi confirmado no SHA citado; conclusões se referem a esse snapshot e ao gateway Linux.
- P130 cobre o release `v0.5.3`; P202 reavalia os caminhos atuais e distingue volume armazenado de volume percorrido.
- Sem build, testes, kernel, tráfego, medição de heap/CPU ou reprodução de pressão de recursos.
- Nenhuma nota ou decisão de adoção muda; Gate A00 segue PENDENTE.

## Fontes fixadas

- [Probe e retorno apenas da fonte após descartar snapshot](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/pool.rs#L391-L477) · [chamada no startup do gateway](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/bin/fips-gateway.rs#L170-L212) · [execução após setup de rede](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/bin/fips-gateway.rs#L579-L599)
- [Proc sem escopo e `snapshot_within` com leitura integral de arquivo](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/pool.rs#L311-L347)
- [Snapshot Netlink sem escopo e caminho escopado](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/conntrack.rs#L40-L78) · [request IPv6 e loop de recebimento até `Done`](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/conntrack.rs#L80-L135)
- [Filtro de escopo limita os mapas retidos ao prefixo, sem lista de mappings](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/pool.rs#L179-L255) · [teto da pool é sobre mappings](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/pool.rs#L12-L22)
- [P130 — custo do snapshot no FIPS `v0.5.3`](A00-P130-FIPS-GATEWAY-CONNTRACK-SNAPSHOT-COST-REVIEW-2026-12-12.md) · [P196 — catch-up do tick no `master`](A00-P196-FIPS-MASTER-CONNTRACK-TICK-CATCHUP-REVIEW-2026-12-12.md)
