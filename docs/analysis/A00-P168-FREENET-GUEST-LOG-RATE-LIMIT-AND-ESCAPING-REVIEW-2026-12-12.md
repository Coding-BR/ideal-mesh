# A00 P168 — limite e escape de logs de guests no Freenet

Data: 12/12/2026.

## Objetivo, escopo e aceite

Revisar o controle de volume e conteúdo de logs originados por contratos e delegates, incluído na release Freenet `v0.2.177`, com foco no [PR #6822](https://github.com/freenet/freenet-core/pull/6822). O escopo cobre o caminho de `freenet_log::info`, diagnósticos de host functions alcançáveis pelo guest, limites compartilhados, escape de texto e as exceções do secret store.

A fonte foi lida em checkout somente leitura, fixado no commit `725d894a545d5c80abed12f53253413d800f336f`. A tag `v0.2.177` aponta para esse commit, mas `git verify-tag` não encontrou assinatura. Nenhum código, script, build ou teste upstream foi executado. O aceite é identificar o que o código limita e distinguir os caminhos que não usam o mesmo orçamento global.

## Evidências estáticas

| Fronteira | Implementação observada | Conclusão limitada |
|---|---|---|
| Entrada de log WASM | `info_at` consulta o orçamento antes de validar argumentos ou ler memória. Lê no máximo `MAX_GUEST_ERROR_TEXT_BYTES` do guest; UTF-8 inválido vira substituição lossy. | Uma chamada com comprimento grande não faz o logger copiar a memória linear inteira. O texto é truncado, não rejeitado. |
| Escape do texto | `needs_escape` cobre caracteres de controle, `\\`, U+2028/U+2029, U+202A–U+202E e U+2066–U+2069. O corte de 1 KiB é aplicado depois do escape e um marcador de truncamento pode ser anexado. | Newlines, escapes de terminal representados por controles, separadores de linha e overrides/isolates listados não viram linhas/controlos ativos no texto. O código não faz normalização nem filtragem geral de caracteres Unicode de formato. |
| Diagnósticos das host functions | `guest_warn!` e `guest_error!` consultam `allowed(id)` antes de emitir. O teste-fonte `host_diagnostics_go_through_the_budget` enumera os níveis diretos aceitos no trecho de host functions e os motivos das exceções. | O orçamento cobre erros de argumentos e outros diagnósticos daquele trecho. A própria varredura declara que não acompanha chamadas em outros arquivos; o store de segredos tem controles separados. |
| Orçamento por invocação | Até 100 linhas ordinárias por invocação registrada. A chamada seguinte pode emitir um aviso único de esgotamento, sujeito aos orçamentos compartilhados; chamadas posteriores são descartadas. Instâncias ausentes ou ainda não registradas usam buckets compartilhados com retorno após operações atômicas quando cheios. | A contagem não depende de cada função host implementar seu próprio limite. O aviso de esgotamento é adicional à contagem de linhas ordinárias e não ignora o teto global. |
| Orçamento por chave e nó | Janelas de um segundo: 200 linhas por contrato/delegate, com LRU de 1.024 chaves; 2.000 linhas globais e reserva adicional de 500 para chaves ainda dentro das primeiras 20 linhas da janela. O total de linhas guest-triggered tem teto de 2.500 por janela. | A expulsão da LRU permite que uma chave reapareça com estado por chave reiniciado; o teto global continua valendo. A reserva não assegura atendimento a toda chave e uma multidão de chaves pode consumi-la. Janelas fixas podem permitir perto de duas vezes a taxa nominal em um intervalo móvel de um segundo. |
| Resumos de supressão | Resumos de janelas encerradas e expulsões têm orçamento próprio de 100 linhas por janela mais até 10 linhas de overflow. | O limite declarado de 110 resumos/s é separado das 2.500 linhas guest-triggered. Contadores podem ser agregados em uma linha de overflow. |
| Secret store | `warn_throttled!` e helpers de quota/I/O escrevem warnings na 1ª, 2ª, 4ª, 8ª ocorrência e assim por diante, por contador estático no processo. Falhas de leitura/enumeração de segredos são logadas no primeiro erro que envenena cada chamada de delegate; novas operações de leitura naquela mesma chamada são recusadas. | Esses warnings não usam o teto global de 2.500 linhas/s e não constituem um teto por segundo; o espaçamento entre ocorrências cresce. Os erros de I/O de segredo podem voltar a aparecer em chamadas de delegate distintas. |
| Outros caminhos autorizados pelo teste-fonte | O scan admite logs diretos para a transição de falha de I/O de segredo e para criação bem-sucedida de delegate filho; o comentário atribui esta última a limites separados de chamada, profundidade e criação no nó. | O número de 2.500 linhas não deve ser interpretado como orçamento universal de todo evento operacional do processo. O caminho de criação usa controles próprios e os erros de segredo usam a regra por chamada descrita acima. |

O cap de 1 KiB se aplica ao texto escapado antes do marcador de truncamento. Os limites são de linhas aceitas pelo código, não uma medição de bytes persistidos, custo do subscriber `tracing`, rotação/retention ou volume final em disco. Também não cobrem logs arbitrários de outros componentes do processo.

## Testes-fonte e declaração upstream

Foram lidos, sem execução, os testes-fonte que cobrem janelas, teto global/reserva com milhares de chaves, expulsões, linhas de resumo, limite por invocação, lock-free para buckets sem instância, UTF-8/escape/truncamento e o scan de diagnósticos host. O PR informa 11.687 testes de `cargo test -p freenet --lib` aprovados e 50 repetições da suíte de `native_api`; são resultados declarados pelo upstream, não reproduzidos aqui. O PR também relata mutation testing e revisões, sem verificação independente neste trabalho.

## Resultado e limites

O código de `v0.2.177` reduz o risco de flooding de logs causado pelo caminho WASM comum: limita o número de linhas por invocação, chave e nó; dá orçamento separado a resumos; e escapa e limita o texto fornecido pelo guest. A reserva favorece chaves pouco ruidosas sob uso normal, mas não é garantia contra competição por muitas chaves.

O teto global deixa de valer para algumas saídas do secret store: warnings selecionados são amortizados por potências de dois e falhas de leitura/enumeration são logadas uma vez por chamada de delegate, não uma vez por segundo no nó. Uma falha persistente combinada com novas chamadas pode repetir esses erros. A sanitização também não é um normalizador Unicode geral. Nenhum desses limites, isoladamente, confirma uma falha explorável; são fronteiras que uma avaliação de operação e observabilidade precisa considerar.

Para o Ideal Mesh, isto é evidência de um padrão parcial para logs de código não confiável, não aprovação para copiar a implementação. Um logger próprio deve especificar separadamente orçamento por execução, chave e processo; tratamento de caracteres de controle; exceções do caminho de storage; e o limite entre número de linhas e custo real de persistência. Nenhuma nota ou decisão de dependência muda; matriz continua N/D e Gate A00 PENDENTE.

- Revisão estática da fonte fixada e leitura dos testes-fonte; nenhum teste executado.
- Sem build, fuzzing, medição de subscriber, disco, retenção, volume em produção ou benchmark.
- A tag `v0.2.177` não tem assinatura verificável nesta checkout.
- Sem mudança arquitetural no Ideal Mesh; ADRs e snapshots permanecem inalterados.

## Fontes fixadas

- [Release Freenet v0.2.177](https://github.com/freenet/freenet-core/releases/tag/v0.2.177) · [PR #6822 e resultados declarados](https://github.com/freenet/freenet-core/pull/6822)
- [Macros, escape e constantes de orçamento](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/native_api.rs#L1849-L1960) · [janelas, reserva e resumos](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/native_api.rs#L1989-L2220) · [bucket por invocação e log WASM](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/native_api.rs#L2235-L2388)
- [Contador por invocação em `InstanceInfo`](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/runtime.rs#L400-L447) · [erros de leitura de segredos por chamada](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/native_api.rs#L1463-L1501) · [testes-fonte e allowlist do scan](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/native_api.rs#L5878-L6060)
- [Throttle do secret store e contadores de warning](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/secrets_store/store.rs#L57-L68) · [limites por ocorrência nas recusas/quota/I/O](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/secrets_store/store.rs#L4550-L4690)
