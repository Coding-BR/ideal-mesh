# A00 P382 — relógio controlado e fronteira dos limitadores na cobertura FMP v0.5.3

Data: 14/12/2026. Rechecagem complementar a P280; nenhum teste, build ou candidato foi executado.

## Objetivo e aceite

Confirmar se o teste integrado com refill e relógio pausado no release FIPS v0.5.3 exercita o mesmo limiter global de msg1 FMP usado por rekey. Aceite: distinguir HandshakeRateLimiter de SessionSetupRateLimiter e indicar qual relógio e caminho de pacote cada teste cobre. O risco é contar cobertura de um limitador por link de outro protocolo como evidência para o bucket compartilhado FMP.

## Revisão fixada e método

FIPS v0.5.3, commit f4a5b4a8e61e340e6be7551608109a5c399f8353. Leitura estática de src/node/rate_limit.rs, src/node/mod.rs, handlers de handshake e sessão, e testes handshake.rs, session.rs e heartbeat.rs. A análise complementa o recorte de limiter/rekey do P280; não reavalia o candidato nem a conclusão de P280.

## Evidências

1. **O bucket FMP é uma instância compartilhada no Node.** build_msg1_rate_limiter cria um HandshakeRateLimiter com buckets separados para Stranger e EstablishedLink; a classe EstablishedLink é dimensionada pelo limite de peers, intervalo temporal e orçamento de retries. O handler classifica o msg1 pela conexão existente e chama start_handshake; se o bucket recusa, registra DEBUG e retorna antes do processamento do handshake. Portanto, vários peers estabelecidos que enviam msg1 ao mesmo Node competem pelo bucket EstablishedLink comum. [Construção do limiter](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/mod.rs#L848-L864) · [classes e admissão](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/rate_limit.rs#L335-L405) · [recusa antes do handshake](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/handshake.rs#L590-L615).

2. **A recarga do bucket FMP é testada isoladamente com tempo real.** test_token_bucket_refill drena o bucket, dorme por 50 ms com thread::sleep e compara a recarga com tolerância. msg1_classes_draw_on_separate_buckets verifica separadamente a exaustão de Stranger e EstablishedLink; não usa peers, handler ou rekey. Essas fixtures cobrem o algoritmo e a separação das classes, mas não dão ao cenário FMP integrado um relógio controlável para contar recusas e retomada. [Refill unitário](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/rate_limit.rs#L566-L599) · [exaustão das classes](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/rate_limit.rs#L786-L814).

3. **A integração de rekey cobre respostas perdidas num único par.** walk_ladder_losing_msg2s dirige os resends em tempos definidos e descarta as respostas msg2; outros casos recuperam o handshake quando um msg1 reenviado recebe a resposta retida. Essas fixtures verificam cutover e progresso de um link, mas não enchem nem observam o bucket EstablishedLink compartilhado por vários peers. Os testes de heartbeat também usam um par e podem ajustar diretamente a contagem de retries para testar a expiração do link; não produzem uma recusa RateLimit real. [Escada com msg2 perdido](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/session.rs#L1564-L1594) · [recuperação após resend](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/session.rs#L2039-L2128) · [heartbeat e orçamento de retry](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/heartbeat.rs#L103-L164).

4. **O teste com relógio pausado cobre outro limitador.** A integração test_a_drained_setup_bucket_refills_and_admits_the_next_legitimate_setup pausa o relógio Tokio, avança o tempo explicitamente, verifica o contador setup_rate_limited e estabelece a sessão após refill. Porém, ela chama handle_session_datagram e usa SessionSetupRateLimiter, com buckets por link peer; o caminho de msg1 FMP usa HandshakeRateLimiter no handler de handshake. Essa evidência testa bem o limiter de SessionSetup, mas não cobre o bucket FMP compartilhado descrito no P292-FIP-02. [Integração de refill SessionSetup](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/tests/session.rs#L6425-L6460) · [chamada do limiter SessionSetup](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/session.rs#L895-L905) · [limiter por link](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/rate_limit.rs#L448-L516).

## Consequência para P280 e P292-FIP-02

P280 continua correto: o release combina testes unitários do bucket, integração de rekey num par e testes de heartbeat, mas as fontes dirigidas não mostram a competição de vários peers pelo bucket EstablishedLink seguida de recusa por taxa e recuperação. P382 qualifica que o teste de refill com relógio controlado pertence ao limiter per-link de SessionSetup; o teste unitário de refill do bucket msg1 usa espera real.

Uma validação futura do P292-FIP-02 precisa usar a mesma instância de HandshakeRateLimiter no caminho de handle_msg1, vários peers estabelecidos e entrega/relógio controláveis. Deve distinguir msg1 admitidos, recusados e perdidos no transporte; continuar após refill/backoff; e observar cutover, tráfego útil e heartbeat para detectar sessão presa sem inferir liveness somente pelo heartbeat. Cobrir perda seletiva de msg1 e de msg2 separadamente evita atribuir perda de transporte à recusa do limiter.

## Limites e conclusão

Esta é uma leitura estática dos arquivos e fixtures citados, não busca exaustiva de todo harness. Nenhum teste, build, benchmark, tráfego ou candidato foi executado. Não se demonstra defeito, indisponibilidade ou exploração. Sem mudança de código, dependências, arquitetura, SPEC, ADR, snapshot, notas ou seleção. Gate A00 e aceite P35 permanecem pendentes.
