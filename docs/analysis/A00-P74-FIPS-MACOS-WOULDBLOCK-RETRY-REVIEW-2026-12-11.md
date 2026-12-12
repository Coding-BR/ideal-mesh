# A00 P74 — retry `WouldBlock` no envio UDP macOS/FIPS

Data: 11/12/2026.

## Objetivo, escopo e aceite

Verificar se o orçamento configurado de retry/descarte do envio UDP no macOS limita também erros `WouldBlock`. Revisão estática do FIPS v0.5.3 no commit `f4a5b4a8e61e340e6be7551608109a5c399f8353`. **Interfaces afetadas:** socket UDP não bloqueante, `SendBackpressurePacer`, `send_one_with_backpressure` e worker macOS que drena o grupo. **Critérios de aceite:** rastrear classificação do erro, contadores/limiares do pacer e condição de saída do loop; descrever apenas o comportamento condicional do syscall. Sem build, testes ou runtime.

Referências FIPS: [socket aberto/adotado como não bloqueante](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/transport/udp/io/unix.rs#L44-L60), [classificação de backpressure](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/encrypt_worker.rs#L1497-L1505), [ramo `WouldBlock` e contadores](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/encrypt_worker.rs#L1536-L1578), [limiares padrão macOS](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/encrypt_worker.rs#L1612-L1649), [loop do envio individual](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/encrypt_worker.rs#L2779-L2818), [chamada no worker macOS](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/encrypt_worker.rs#L987-L1030) e [chamada no flush Unix não Linux](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/encrypt_worker.rs#L1436-L1462).

## Evidências

- `UdpRawSocket::open` configura o socket como não bloqueante; `WouldBlock` é classificado como erro de backpressure pelo worker.
- No pacer, o ramo `WouldBlock` zera `consecutive_full` e `full_since_sleep`, chama `yield_now()` e retorna `false` antes de consultar os limiares de descarte ou sono.
- No macOS, os defaults são `sleep_after = 4` e `drop_after = 256`. Esses limites contam outros erros de backpressure, como ENOBUFS/ENOMEM; a sequência de `WouldBlock` não os alcança porque seus contadores são zerados a cada tentativa.
- `send_one_with_backpressure` só abandona o datagrama quando `pause()` retorna `true` e `drop_on_backpressure` está ativo. Para `WouldBlock`, o retorno é sempre falso, então o helper volta ao syscall em loop, cedendo a thread. O caminho de dados pode ter a flag ativa, mas ela não limita este caso.

## Resultado e limites

Há uma lacuna condicional na política de retry macOS: o orçamento documentado como limite de head-of-line vale para erros contados pelo pacer, mas não para um fluxo persistente de `WouldBlock`. Nesse caso o envio individual não retorna enquanto o syscall continuar reportando a condição; a thread que está drenando o grupo não avança para os próximos datagramas até o envio ter sucesso ou ocorrer outro erro.

Não foi demonstrado que um socket real permaneça nesse estado nem por quanto tempo; também não se afirma bloqueio da thread, pois o loop cede via `yield_now()`. O ponto é que a flag e o teto de tentativas não limitam o retry se o kernel reportar continuamente `WouldBlock`. P74 complementa P73: o P73 cobre o branch Linux, que ignora a flag/pacer no retry em lote; este relatório cobre o helper não Linux usado no macOS. A00 permanece pendente.

Para uma integração própria, decidir se `WouldBlock` deve consumir o orçamento de descarte ou usar um deadline separado, preservando explicitamente o tratamento de controle. Cobrir deterministicamente `WouldBlock` e ENOBUFS em testes antes de adoção. Sem mudança upstream ou arquitetural.
