# A00 P195 — consistência do dump conntrack no FIPS `master`

Data: 12/12/2026 (America/Sao_Paulo; branch revalidado após 00:00 UTC de 13/12).

## Objetivo, escopo e aceite

**Objetivo:** verificar se o leitor Netlink do FIPS no branch atual distingue um dump completo de outro que o kernel marcou como interrompido e potencialmente inconsistente.

**Escopo:** FIPS `master`, SHA `f89d36765d0e2acf028aea2e5a82481036c13052`, nos caminhos `gateway/conntrack.rs`, `gateway/pool.rs` e `bin/fips-gateway.rs`, comparados à documentação atual do protocolo Netlink do kernel. `git ls-remote` confirmou que `master` continuava nesse SHA durante a revisão. Leitura estática somente.

**Aceite:** acompanhar o flag desde o cabeçalho Netlink até a marca de sucesso do snapshot e a decisão do pool, delimitando alcance e efeito sem inferir reprodução ou gatilho remoto.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Alcance | `SystemConntrack` tenta Netlink quando `/proc/net/nf_conntrack` retorna `NotFound`. O leitor requer `CAP_NET_ADMIN` no namespace do gateway. | O caminho revisto depende de Linux sem o arquivo proc disponível e do gateway ter a capacidade já necessária para NAT. |
| Recepção do dump | `dump_into` pede `NLM_F_DUMP`, lê mensagens até `Done` e passa cada buffer a `count_dump`. | A operação depende da conclusão do dump multipart do kernel. |
| Flag de consistência | `count_dump` descarta mensagens com sequência diferente, retorna `Done` ao ver o payload `Done` e não verifica `message.header.flags`. O comentário diz expressamente que um dump marcado pelo kernel como interrompido é contado como recebido. | Um `NLM_F_DUMP_INTR` não torna o resultado erro nem solicita nova tentativa nessa camada. A API devolve a amostra acumulada como conclusão normal. |
| Contrato do kernel | A documentação Netlink diz que `NLM_F_DUMP_INTR` pode aparecer em qualquer mensagem do dump, inclusive em `NLMSG_DONE`; indica que o dump pode estar inconsistente, por exemplo com objetos ausentes, e orienta userspace a tentar novamente. | O sinal existe precisamente para distinguir uma resposta encerrada de um snapshot potencialmente incompleto. |
| Estado do snapshot | O caminho `empty_within` inicia o snapshot com `read = true`. Quando `read_conntrack` recebe `Ok(snapshot)`, registra uma leitura bem-sucedida; `tick` consulta a contagem normalmente. | Um dump interrompido não é representado como indisponível ou incompleto pelo consumidor. |
| Efeito no pool | Para cada mapping, `sessions_for` alimenta a contagem; apenas `sessions > 0` renova `last_referenced`. Um mapping ativo sem sessões observadas pode entrar em `Draining` depois do TTL e emitir remoção após o grace se as amostras seguintes também não mostrarem o fluxo. | Se a inconsistência omitir um fluxo ativo e a evidência continuar ausente ao longo dessas janelas, o pool pode deixar de protegê-lo; duração e ocorrência não foram medidas. |

## Resultado e classificação

O leitor aceita `NLMSG_DONE` como conclusão sem examinar `NLM_F_DUMP_INTR`, embora a documentação do kernel permita que esse flag sinalize dados ausentes e recomende repetir o dump. O próprio comentário do leitor confirma que essa é uma decisão de aceitar dumps interrompidos como amostras, comparando-os à leitura não atômica do arquivo proc.

Essa decisão pode reduzir falhas de leitura que converteriam o snapshot inteiro em indisponível, mas também permite que uma amostra com entradas faltantes seja marcada como leitura válida. Se uma entrada de sessão ativa ficar ausente em amostras repetidas durante TTL e grace, sem consulta DNS renovar o mapping, a contagem pode deixar de mantê-lo ativo e o gateway pode remover suas regras NAT. A cadeia é condicional ao caminho Netlink, à emissão do flag, à omissão da entrada relevante e ao tempo de ausência; não foi reproduzida.

Classificação: lacuna condicional de consistência e disponibilidade no gateway Linux em desenvolvimento. O flag vem da resposta do kernel no namespace local; esta revisão não encontrou um caminho pelo qual um peer da malha possa forjá-lo nem demonstra que tráfego remoto cause a inconsistência. Não é uma conclusão de soundness de memória, exploração ou falha observada.

A decisão pendente é se o snapshot interrompido deve ser descartado/repetido com limite explícito, ou se a política best-effort deve permanecer e seus efeitos sobre pinning serem aceitos. A leitura estática não escolhe essa política. P195 não altera P148, cuja aplicabilidade continua restrita ao release `v0.5.3`; também não aprova o branch `0.6.0-dev`. Gate A00 continua PENDENTE, matriz N/D, sem alteração de nota, arquitetura, ADR ou snapshot.

## Limites

- Restrito ao caminho conntrack do gateway Linux no SHA informado; não audita a implementação nftables nem o restante do branch `0.6.0-dev`.
- Sem build, teste, Miri, gateway, syscall Netlink, mudança de firewall ou tráfego.
- Não foram observados `NLM_F_DUMP_INTR`, dumps incompletos, dados de conntrack ou remoções NAT em execução.
- A consequência sobre mappings depende de TTL/grace, das entradas omitidas e de leituras futuras; nenhum deployment foi inspecionado.

## Fontes

- [`count_dump` e tratamento do payload `Done` no FIPS `master`](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/conntrack.rs#L100-L135)
- [Pedido Netlink, timeout por recepção e leitura até `Done`](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/conntrack.rs#L22-L78)
- [Snapshot e atualização do pool](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/pool.rs#L208-L255)
- [Contagem, TTL e transição `Active`/`Draining`](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/pool.rs#L1519-L1612)
- [Tick e consumidor de conntrack no gateway](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/bin/fips-gateway.rs#L58-L91)
- [Documentação do kernel — consistência de dumps Netlink](https://kernel.org/doc/html/next/userspace-api/netlink/intro.html#dump-consistency)
- [P129 — impacto de snapshot conntrack indisponível no FIPS `v0.5.3`](A00-P129-FIPS-GATEWAY-CONNTRACK-READ-FAILURE-REVIEW-2026-12-12.md)
- [P194 — alcance de Rustables no FIPS atual](A00-P194-FIPS-MASTER-RUSTABLES-REACHABILITY-RECHECK-2026-12-12.md)
