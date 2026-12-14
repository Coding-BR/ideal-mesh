# A00 P280 — cobertura integrada do limiter de rekey no FIPS v0.5.3

Data: 14/12/2026.

## Objetivo e critérios

Reexaminar no release candidato `v0.5.3` a lacuna de cobertura P277. Critério: separar testes do limiter, do core FMP, do handler de msg1 e da integração de rekey; verificar se algum caso conduz vários peers pelo bucket EstablishedLink compartilhado, provoca `RateLimit` e observa retomada depois do refill/backoff. Risco: descrever a cobertura do release como igual à do `master` sem reconhecer os testes adicionais de pares com mensagens perdidas.

## Revisão fixada e método

FIPS `v0.5.3`, commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`; o tag foi confirmado com `git ls-remote`. Leitura estática dirigida de `src/node/rate_limit.rs`, `src/proto/fmp/tests/core.rs`, `src/node/tests/unit.rs`, `src/node/tests/session.rs`, `src/node/tests/heartbeat.rs` e do registro de testes do Node. O checkout temporário foi consultado apenas como fonte; nenhum código ou teste foi executado.

## Evidências

1. **O limiter e seu bucket EstablishedLink têm testes unitários.** `msg1_classes_draw_on_separate_buckets` consome o bucket Stranger e depois consome até esgotar o EstablishedLink, confirmando `RateLimit` na próxima aquisição. Uma fixture separada verifica burst 128 e taxa 6,4/s para os defaults. Esses testes não têm peers, `handle_msg1`, rekey ou retry. ([separação e exaustão de classes](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/rate_limit.rs#L786-L814), [derivação default](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/rate_limit.rs#L817-L827))

2. **O core FMP testa contador e escada separadamente.** Casos puros testam o limiar do contador e a classificação de retransmissão/backoff, inclusive abandono ao atingir `max_resends`. Eles passam snapshots ao core e não consomem o limiter de entrada. ([gatilho por contador](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/proto/fmp/tests/core.rs#L177-L193), [testes de resend e limite](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/proto/fmp/tests/core.rs#L255-L321))

3. **Há teste do handler para a classe EstablishedLink, mas não de sua exaustão.** `established_link_msg1_admitted_when_stranger_bucket_drained` entrega três `msg1` ao handler e recebe `msg2`, mostrando que o bucket Stranger vazio não impede mensagens classificadas como EstablishedLink. A fixture não esgota o bucket EstablishedLink; usa fontes de teste marcadas por endereço e não dirige uma sequência de rekey de peer ativo. ([fixture do handler](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/unit.rs#L3149-L3189))

4. **O release também tem integração de rekey entre um par de nós com perda e recuperação.** A fixture de `session.rs` dirige os resends em +1, +3, +7, +15, +31 e +63 s enquanto perde as respostas `msg2`. Outro caso entrega um `msg1` reenviado, recupera o `msg2` retido e completa o rekey. Isso cobre uma interação real de retry e progresso para um link, uma vez que o bucket está longe de esgotar. Não há vários peers concorrendo pelo EstablishedLink compartilhado. ([escada de um par com respostas perdidas](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/session.rs#L1564-L1594), [recuperação após resend](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/session.rs#L2040-L2128))

5. **A busca dirigida não encontrou o caso combinado.** Nas fixtures de rekey/limiter examinadas, não foi localizado um cenário que alinhe vários links estabelecidos no mesmo nó, esgote o bucket inbound, confirme uma recusa `RateLimit` pelo handler e depois avance os retries até observar se há progresso após refill/backoff. Os testes de `session_setup_rate_limited` pertencem ao limiter separado de FSP SessionSetup e não preenchem essa lacuna FMP. Essa conclusão se limita aos arquivos e símbolos revistos; não afirma ausência em qualquer outro harness ou execução externa.

## Conclusão e próximo critério

P280 refina P277 para o release candidato: `v0.5.3` tem cobertura integrada de rekey em um par, incluindo perda de `msg2` e recuperação via resend, além dos testes separados de bucket e core. A lacuna restante é mais específica: a interação de concorrência entre vários peers, o bucket EstablishedLink compartilhado, a recusa por taxa e o progresso subsequente não aparece nas fixtures dirigidas.

Para a avaliação do Ideal Mesh, um teste futuro pode usar relógio determinístico e peers estabelecidos controlados, registrar admissões/recusas da mesma instância do handler e continuar após refill/backoff para verificar recuperação. O teste deve também distinguir retry enviado pelo transporte de `msg1` recusado antes do core. Nenhuma nota ou seleção de candidato muda.

## Escopo e limites

Revisão estática do tag pinado e busca dirigida nas fixtures citadas. Nenhum teste, build, benchmark ou tráfego foi executado. O resultado é uma lacuna de cobertura observada nas fontes consultadas, não evidência de defeito ou indisponibilidade. Sem alteração de código, dependências, arquitetura, ADR ou snapshot. Gate A00 permanece PENDENTE.
