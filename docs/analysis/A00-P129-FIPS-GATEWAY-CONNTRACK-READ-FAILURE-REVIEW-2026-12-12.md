# A00 P129 — falha de leitura conntrack pode remover mappings ativos no gateway FIPS

Data: 12/12/2026.

## Objetivo, escopo e aceite

**Objetivo:** rastrear como uma falha ao ler conntrack afeta a contagem de sessões e a expiração de mappings do gateway FIPS.

**Escopo:** FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; seleção proc/netlink, `read_conntrack`, ciclo do pool e testes-fonte relacionados. Leitura estática; nenhum daemon, kernel, Netlink, nftables, build, teste ou tráfego foi executado.

**Riscos do método:** não foi simulado erro real de permissão, timeout ou leitura parcial; não se observou o estado de conntrack ou o resultado em tráfego de produção. A consequência depende da duração do erro e dos valores configurados de TTL e grace.

**Interfaces e impacto:** leitor de conntrack → snapshot do tick do pool → transição/reclamação de mapping → `NatCommand::Remove`. O recorte não altera protocolo, arquitetura ou fonte upstream.

**Aceite:** confirmar a política de fallback, o valor usado após erro, a transição temporal do pool e se os testes-fonte exercitam sessão ativa durante indisponibilidade sustentada.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Seleção da fonte | `SystemConntrack::read` tenta `/proc/net/nf_conntrack`; só tenta Netlink quando o arquivo retorna `NotFound`. Erros como permissão negada encerram a leitura sem consultar Netlink. O leitor Netlink define timeout de 2 s para cada recepção. | Uma fonte alternativa existente não é tentada para toda classe de falha local. O timeout por recepção não é um limite total do dump. |
| Erro convertido em zero | `read_conntrack` converte erro do snapshot e erro de `spawn_blocking` em `ConntrackSnapshot::default()`. A mensagem de warning diz que toda mapping passa a ler zero sessões. Não há reutilização do último snapshot válido. | A amostra é tratada como ausência de sessões, embora o estado real seja desconhecido. |
| Tick do pool | `tick` grava `sessions_for(virtual_ip)` em cada mapping. Somente `sessions > 0` atualiza `last_referenced` dentro do tick; em `Active`, sem sessões, o mapping entra em `Draining` quando passa o TTL. Uma nova consulta DNS também renova o relógio de mapping já marcado como `used`. Se o próximo tick continuar sem sessões, o fim do grace gera `MappingRemoved`. O tick roda a cada 10 s. | Falhas repetidas podem fazer uma sessão ainda ativa deixar de proteger seu mapping se não houver uma consulta DNS renovando-o, levando à remoção das regras NAT após TTL + grace, sujeito à quantização dos ticks. |
| Estado de evidência | Após três ticks sem leitura, `evidence.trusted` fica falso; após três leituras válidas consecutivas, volta. Essa flag afeta o uso de replies/bindings, mas não troca o snapshot vazio nem impede `sessions_for` de retornar zero para mappings existentes. | O limiar de três erros não evita que a falta de amostra interrompa a atualização de sessão durante a janela de outage. |
| Testes-fonte | Foram revisados testes de binding sobrevivente a leituras incompletas/falhas, troca do estado `trusted` e retenção de endereço após remoção NAT. Não foi encontrado teste-fonte que mantenha uma sessão ativa durante erros de leitura por TTL + grace e confirme que ela não é removida. | Coberturas próximas não demonstram a semântica de sessão ativa sob indisponibilidade sustentada. Nenhum teste foi executado. |

## Resultado e classificação

**Snapshot indisponível é aplicado como snapshot vazio.** Durante falha sustentada do leitor, cada tick registra zero sessões para todos os mappings. Um mapping `Active` deixa de renovar `last_referenced` com conntrack; depois do TTL, pode entrar em `Draining` e, após o grace sem uma leitura que revele sessões, emite `MappingRemoved`. O loop principal converte esse evento em remoção NAT.

Com os defaults documentados de TTL de 60 s e grace de 60 s, uma indisponibilidade que persista por aproximadamente esse período após a última observação de atividade, sem nova consulta DNS que renove um mapping já marcado como `used`, pode cortar fluxos ainda presentes. A duração exata inclui o intervalo de tick e depende da última leitura boa, do TTL/grace configurados e do estado do mapping. A mesma falha de leitura também pode ser causada por permissão ou erro de I/O no proc; nesses casos o código atual não tenta Netlink como fallback. O caminho não foi reproduzido, e não se afirma que a fonte configurada falhe em deployment real.

O efeito é uma condição local de disponibilidade/continuidade de sessão; não há evidência de gatilho remoto, remoção de regra em kernel ou impacto observado. O comentário de `read_conntrack` reconhece a escolha: evitar que erro de leitura prenda mappings indefinidamente aceita o risco oposto de reclaim antecipado.

Revisar uma representação explícita de “estado desconhecido”, separada de “zero sessões”, com política limitada de retenção da última amostra válida ou de proteção temporária contra expiração. Revisar também o fallback para Netlink diante de erros proc recuperáveis. Cobrir no futuro erro sustentado, sessão ativa, TTL/grace, recuperação de leitura e resultado do evento NAT em teste isolado.

## Limites e próximos passos

- Restrito ao gateway Linux no SHA fixado; não avalia implementação de conntrack no kernel nem operação de uma instalação real.
- Sem build, testes, daemon, syscalls, Netlink, alteração de firewall ou tráfego.
- A disponibilidade do leitor, a duração da falha e a configuração de TTL/grace não foram medidas.
- P124–P128 analisam outras fronteiras do gateway; este recorte cobre a semântica de estado quando a amostra conntrack falha, sem inferir vulnerabilidade remota.
- Matriz N/D, revisão humana, fallback de arquitetura e decisão de seleção continuam pendentes; gate A00 PENDENTE.
- Sem mudança de arquitetura; ADRs e snapshots mantidos.

## Fontes fixadas

- [Erro de leitura convertido em snapshot vazio](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L72-L107)
- [Escolha proc/netlink e fallback somente para `NotFound`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/pool.rs#L314-L347)
- [Timeout do leitor Netlink por recepção](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/conntrack.rs#L25-L65)
- [Limiar de evidência e atualização das sessões no pool](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/pool.rs#L622-L633)
- [Contagem de sessões e expiração Active/Draining](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/pool.rs#L1442-L1538)
- [Renovação de TTL em consultas de mappings usados](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/pool.rs#L1297-L1307)
- [Tick do pool a cada 10 s](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L662-L723)
- [Remoção NAT após `MappingRemoved`](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/bin/fips-gateway.rs#L743-L766)
- [Defaults documentados de TTL e grace](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/docs/reference/configuration.md#L932-L946)
- [Testes de unread/binding e remoção](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/gateway/pool.rs#L2887-L2940)
