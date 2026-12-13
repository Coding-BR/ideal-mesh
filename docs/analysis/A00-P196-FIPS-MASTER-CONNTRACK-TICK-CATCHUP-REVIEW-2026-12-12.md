# A00 P196 — recuperação em rajada dos ticks conntrack no FIPS `master`

Data: 12/12/2026 (America/Sao_Paulo; branch revalidado após 00:00 UTC de 13/12).

## Objetivo, escopo e aceite

**Objetivo:** verificar como o tick periódico do pool se comporta quando uma leitura conntrack leva mais que o período nominal de 10 segundos.

**Escopo:** FIPS `master`, SHA `f89d36765d0e2acf028aea2e5a82481036c13052`, no agendador de `fips-gateway`, leitor Netlink conntrack e versão Tokio travada. `git ls-remote` confirmou que `master` continuava nesse SHA durante a revisão. Leitura estática somente.

**Aceite:** rastrear duração do trabalho, espera do tick e política de ticks perdidos; delimitar o efeito sem extrapolar para saturação observada.

## Evidências

| Fronteira | Evidência estática | Conclusão limitada |
|---|---|---|
| Agendamento | O gateway cria `tokio::time::interval(10 s)` e, no ramo do tick, aguarda `read_conntrack` antes de atualizar o pool. Não configura `set_missed_tick_behavior`. | Um tick lento impede esse loop de consumir ticks seguintes enquanto o trabalho atual não termina. |
| Política efetiva | O `Cargo.lock` fixa Tokio `1.53.1`. O código dessa versão define `MissedTickBehavior::Burst` como padrão; ticks vencidos são produzidos tão rapidamente quanto possível até o intervalo alcançar a agenda atual. | A espera do próximo tick pode terminar imediatamente depois de um ciclo lento; não há atraso automático de 10 s após esse ciclo. |
| Duração do leitor | O Netlink configura `READ_TIMEOUT` de 2 s para cada trecho da resposta e repete `recv_from_full` até `Done`. O timeout por recepção não é um orçamento total do dump. | Um dump com múltiplos trechos pode passar de 10 s; a revisão não mediu se isso ocorre em uma tabela real. |
| Trabalho repetido | Cada ciclo chama `snapshot_within` antes de `pool.tick`; o leitor solicita dump IPv6 e percorre as respostas completas, ainda que retenha somente entradas do prefixo configurado. | Durante recuperação de ticks, o loop pode iniciar snapshots completos em sequência, serialmente, até alcançar a agenda. Não são leituras concorrentes. |
| Runtime | A leitura roda em `spawn_blocking`; o comentário do gateway explica que isso evita bloquear o runtime current-thread usado pelo resolvedor DNS. | A consequência considerada é custo/cadência do worker e do kernel; esta revisão não indica bloqueio do runtime DNS pelo próprio dump. |

## Resultado e classificação

O trabalho do tick é aguardado antes do próximo ciclo, mas a política padrão do Tokio não desloca a agenda depois de um atraso: ela emite os ticks vencidos em rajada. Como cada passagem pelo ramo inicia outra leitura conntrack integral, um ciclo que exceda o período pode ser seguido por uma nova leitura imediata. Se o tempo de cada ciclo continuar acima de 10 s, o loop pode manter leituras serializadas sem o intervalo nominal entre elas.

Isso pode aumentar o uso de CPU, memória transitória e atividade Netlink durante um período de tabela grande ou resposta lenta, e alterar a cadência efetiva de manutenção do pool. Não foi demonstrado que um tamanho específico de tabela ultrapasse o período; não houve medição, execução ou evidência de saturação. Como a leitura usa `spawn_blocking`, não se atribui a esse caminho sozinho uma parada do runtime DNS.

Classificação: risco condicional de amplificação de trabalho e desvio de cadência no gateway Linux em desenvolvimento. Não há gatilho remoto estabelecido nem impacto observado. P130 já documenta o custo do snapshot completo no release anterior; P196 limita-se à política de recuperação do agendador no branch atual. Não reabre P131, que trata de shutdown.

A decisão pendente é se o serviço deve preservar a agenda em rajada ou configurar uma política explícita como `Skip`/`Delay`, conforme o compromisso pretendido entre cadência e carga. P196 não escolhe essa política nem altera código. Gate A00 continua PENDENTE, matriz N/D, sem alteração de nota, arquitetura, ADR ou snapshot.

## Limites

- Restrito ao tick periódico do pool e à leitura conntrack no SHA informado; não audita os demais trabalhos do gateway.
- Análise estática do fonte e das versões pinadas; sem build, testes ou execução.
- Nenhuma duração de dump, consumo de recursos, atraso DNS ou backlog de ticks foi medido.
- A condição depende de um ciclo exceder o período; não se afirma que isso ocorra em deployment.

## Fontes

- [Tick de 10 s, leitura aguardada e atualização sequencial do pool](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/bin/fips-gateway.rs#L3183-L3241)
- [Leitura em `spawn_blocking`](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/bin/fips-gateway.rs#L2085-L2113)
- [Timeout por trecho e loop até `Done`](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/crates/fips/src/gateway/conntrack.rs#L1116-L1217)
- [Versão Tokio `1.53.1` no lockfile](https://github.com/jmcorgan/fips/blob/f89d36765d0e2acf028aea2e5a82481036c13052/Cargo.lock#L3355-L3368)
- [Tokio `1.53.1` — política padrão Burst e definição do comportamento](https://github.com/tokio-rs/tokio/blob/tokio-1.53.1/tokio/src/time/interval.rs#L1742-L1783)
- [P130 — custo do snapshot conntrack no FIPS `v0.5.3`](A00-P130-FIPS-GATEWAY-CONNTRACK-COST-REVIEW-2026-12-12.md)
- [P131 — espera do shutdown do gateway no FIPS `v0.5.3`](A00-P131-FIPS-GATEWAY-SHUTDOWN-WAITS-FOR-CONNTRACK-REVIEW-2026-12-12.md)
