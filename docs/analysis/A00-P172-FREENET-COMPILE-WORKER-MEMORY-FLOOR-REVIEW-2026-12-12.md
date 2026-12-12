# A00 P172 — piso de memória do compile worker no Freenet

Data: 12/12/2026.

## Objetivo e escopo

Revisar o PR [#6776](https://github.com/freenet/freenet-core/pull/6776), incluído na release [v0.2.177](https://github.com/freenet/freenet-core/releases/tag/v0.2.177). O escopo cobre o piso de `RLIMIT_DATA` por contagem de threads, a admissão pelo orçamento do serviço, a sincronização entre o piso e o processo worker, efeitos do probe de inicialização e limites da evidência de memória.

A fonte foi lida estaticamente no checkout fixado em `725d894a545d5c80abed12f53253413d800f336f`. Nenhum código, script, build ou teste upstream foi executado.

## Implementação observada

| Aspecto | Evidência | Conclusão limitada |
|---|---|---|
| Piso por threads | `data_floor_for_threads` calcula `1,5 × (328 + 88 × t) MiB`, com `t` limitado a 1–4. Os pisos são 624, 756, 888 e 1.020 MiB. | A função evita aplicar sempre o piso máximo a hosts com menos threads e mantém o piso de quatro threads abaixo do ceiling de 1 GiB. |
| Piso versus teto | `worker_cap` admite o worker somente se o headroom livre atingir o piso; a concessão é o headroom disponível, até o teto de 1 GiB. O cálculo usa 90% do limite do serviço, menos RSS atual do nó e reservas concorrentes. | O piso é o limiar mínimo para iniciar um worker, não o limite máximo de memória do worker. No ponto exato do piso, o worker recebe só esse valor; com mais headroom pode receber até 1 GiB. |
| Thread count capturado | `Isolation::for_node_with_entry` lê `compile_threads()` uma vez e fornece o mesmo valor para `Policy::for_threads` e `Launcher::production`. | A política e o worker partem da mesma contagem inicial. O PR foi motivado por um aumento posterior de afinidade/quota poder elevar a contagem do worker acima do piso calculado. |
| Limite no processo filho | O launcher chama `env_clear()` e depois injeta `FNCW_COMPILE_THREADS`; o filho limita `compile_threads()` ao valor recebido. O protocolo de mensagens não muda. | Uma mudança ascendente de CPU após a inicialização não aumenta os threads do worker já dimensionado. `0` é elevado a 1; texto inválido é ignorado, mas o launcher de produção sempre escreve um inteiro. |
| Probe de inicialização | Para avaliar headroom, o probe considera o maior entre RSS atual e 1,5 GiB como RSS do nó. Se não puder obter o piso, o probe marca o isolamento indisponível. O modo `enforce` é o padrão no Linux; a documentação da release diz que, abaixo do limiar, compila sem o worker e reporta degradação. | Um piso maior amplia os casos de inicialização fail-open: o nó permanece disponível, mas compila sem o limite de processo. Isso não é a mesma coisa que o limite dinâmico de memória durante uma compilação já isolada. |
| Efeito de memória informado | Com limite mínimo `(RSS de referência + piso) / 0,9`, os limiares arredondados são cerca de 2,35 GiB (1 thread), 2,49 GiB (2), 2,64 GiB (3) e 2,78 GiB (4). | Os valores derivam do probe e da política de headroom; não são uma reserva fixa de RAM do serviço. O PR estima que `MemoryMax=2432M` passa de `enforce` para degradado e que hosts com 4+ cores, sem quota, abaixo de ~3,7 GiB perdem a compilação bounded. Esses efeitos de frota são estimativas do PR, não medição independente nossa. |
| Dados de dimensionamento | O PR relata 148 contratos/delegates reais e medições em binários release `x86_64-musl`; os números `aarch64-musl` vieram de pico de commit sob `qemu-aarch64` combinado ao offset x86-64, não de `VmData` medido nativamente. | No cenário de três threads, o piso de 888 MiB fica aproximadamente 0,5% acima de 1,5× os 589 MiB inferidos para aarch64. Isso é margem estreita sobre uma estimativa, não validação nativa de RLIMIT_DATA em ARM64. Os números e a explicação do allocator são declarações do PR, não foram reproduzidos aqui. |
| Pool do processo principal | O worker fixa seu pool via ambiente, mas o pool Rayon do nó é uma `OnceLock` separada, criada na primeira compilação e que chama `compile_threads()` independentemente. O orçamento de compilações aceitas pode reutilizar a necessidade estimada pelo RSS do worker. | Resta uma condição a validar: se a disponibilidade de CPU subir entre a criação da `Isolation` e a primeira compilação no processo principal, o worker pode julgar com menos threads do que o pool que compila os mesmos bytes no nó. As fontes lidas mostram a possibilidade estrutural; não foi reproduzida nem estabelecida como falha operacional. O PR testa o cap no filho, não esta mudança temporal entre processos. |
| Portabilidade | O worker, `Policy` de isolamento e probe estão sob `target_os = "linux"`; outras plataformas usam isolamento inerte. | O novo piso e o comportamento de degradação descritos aqui são específicos ao caminho Linux com worker. |

A função Rust `available_parallelism()` é consultada de novo quando chamada; a documentação oficial ressalva que a estimativa pode divergir de CPU disponível em ambientes limitados, especialmente quando quotas/afinidade não podem ser consultadas. Neste PR, aumentar a contagem também aumenta o piso, mas esse detalhe reforça a necessidade de manter consistentes a contagem capturada no node e a usada pelo pool principal.

## Testes-fonte e declarações upstream

Foram lidos seletivamente os testes de cálculo e clamp do piso (0, acima de 4 e `usize::MAX`), limites exatos do `MemoryBudget`, probe em cada thread count, pool preso a uma CPU e launcher que confirma o cap no processo worker. Também foi lido o teste de RSS/cap do worker. Nenhum teste foi executado neste trabalho.

O PR declara `cargo fmt --all --check`, `cargo clippy --locked -p freenet --lib --bins --tests`, testes da biblioteca para `compile_worker`, um teste de contabilidade de budgets e 7 testes de binário aprovados; a página do PR mostra 23 checks na integração. Não reproduzi build, testes, medições de consumo, mudança real de cgroup/afinidade, ARM64 nativo ou teste de inicialização em `MemoryMax=2432M`. A revisão automatizada do PR apontou ausência de teste direto para `FNCW_COMPILE_THREADS=0` e valor malformado; pelo código, o primeiro vira 1 e o segundo cai na contagem de CPU, e o launcher de produção fornece valor válido.

## Resultado e implicações para o Ideal Mesh

O PR corrige o descompasso local entre o piso de `RLIMIT_DATA` e o número de threads do worker, incluindo a possibilidade de a CPU visível ao filho aumentar após o startup. Em troca, o probe pode classificar mais nós Linux como degradados e deixar compilações sem esse isolamento. A leitura dos dados aarch64 é indireta, com margem especialmente apertada no cenário de três threads.

Para o Ideal Mesh, registre como critérios separados: orçamento mínimo versus teto do processo, efeito fail-open no startup, evidência de pico por arquitetura/allocator e consistência temporal entre recursos capturados pelo supervisor e pools que compilam no processo principal. A última condição é uma pergunta aberta desta leitura estática, não um defeito reproduzido. Nenhuma nota ou decisão muda; Gate A00 continua PENDENTE e a matriz continua N/D.

- Revisão estática do código e leitura seletiva de testes-fonte; nenhum teste executado.
- Sem build, benchmark, reproduções de cgroup/afinidade ou medição ARM64 nativa.
- A tag v0.2.177 não tem assinatura verificável no checkout usado.
- Sem mudança arquitetural no Ideal Mesh; ADRs e snapshots permanecem inalterados.

## Fontes fixadas

- [PR #6776, proposta, medições e testes declarados](https://github.com/freenet/freenet-core/pull/6776) · [release v0.2.177](https://github.com/freenet/freenet-core/releases/tag/v0.2.177)
- [Cálculo do piso e teto](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/engine/compile_worker/caps.rs#L27-L71) · [admissão por headroom](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/engine/compile_worker/caps.rs#L322-L333)
- [captura de threads para policy e launcher](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/engine/compile_worker/isolation.rs#L375-L390) · [probe de headroom e degradação](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/engine/compile_worker/isolation.rs#L519-L570)
- [ambiente limpo e cap do worker](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/engine/compile_worker/supervisor.rs#L47-L120) · [consulta e pool Rayon do processo](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/engine/wasmtime_engine.rs#L324-L363)
- [compile pool principal e caminho Module::new](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/engine/wasmtime_engine.rs#L297-L322) · [reserva de compilações aceitas a partir do worker](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/engine/compile_worker/isolation.rs#L909-L940)
- [testes do piso, probe e launcher](https://github.com/freenet/freenet-core/blob/725d894a545d5c80abed12f53253413d800f336f/crates/core/src/wasm_runtime/engine/compile_worker/caps.rs#L526-L663) · [documentação oficial de `available_parallelism`](https://doc.rust-lang.org/std/thread/fn.available_parallelism.html)
