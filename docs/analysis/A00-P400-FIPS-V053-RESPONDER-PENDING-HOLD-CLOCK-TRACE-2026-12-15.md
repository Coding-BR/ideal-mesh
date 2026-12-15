# A00 P400 — retenção da pending responder no traço FMP (FIPS v0.5.3)

Data: 15/12/2026. Rechecagem estática da janela de vida que protege a resposta msg2 de A na sequência P399, no pin FIPS v0.5.3 f4a5b4a8e61e340e6be7551608109a5c399f8353. Nenhum teste, build, patch upstream ou tráfego foi executado.

## Temporizador real da pending

Ao responder ao msg1, answer_rekey instala a sessão com papel Responder; install_pending grava pending_since = Instant::now(). A decisão de expiração usa pending_since.elapsed() >= hold, e rekey_peer_snapshots calcula esse hold antes de chamar o classificador puro. O core só emite RetirePending para uma pending de responder quando ela venceu o hold; a repetição do msg1 ainda pode obter a resposta guardada enquanto a pending permanece.

O hold é max(drain_max_retention_ms, link_silence_ms). Com os defaults do pin: a ladder soma 31 s (intervalos 1, 2, 4, 8 e 16 s); drain_max_retention_ms tem piso de 120 s e calcula 31 + 30 s de timeout + 30 s de dampening = 91 s, portanto vale 120 s. O comentário do código fixa link_silence_ms em 64 s para os defaults. Assim, a pending responder de A não expira no hold antes de T3, nominalmente 3 s após T0. [Defaults](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/config/node.rs#L136-L145) · [ladder, retenção e hold](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/rekey.rs#L43-L135) · [snapshot da expiração](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/node/handlers/rekey.rs#L385-L405) · [armazenamento do instante e predicado](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/peer/active.rs#L1245-L1252) · [retirement no core](https://github.com/jmcorgan/fips/blob/f4a5b4a8e61e340e6be7551608109a5c399f8353/src/proto/fmp/core.rs#L750-L758).

## Três relógios que a fixture deve manter distintos

1. O clock test-only do HandshakeRateLimiter decide o refill dos tokens, conforme P396.
2. O now_ms explícito em resend_pending_rekeys agenda os retries T1–T4, conforme P399.
3. ActivePeer.pending_since usa std::time::Instant real. Avançar os dois relógios de teste por três segundos não faz esse timer expirar; somente tempo monotônico real decorrido pode fazê-lo.

Portanto, T3 é um avanço lógico do clock do bucket e do parâmetro now_ms, não uma espera real de três segundos. A fixture não deve inserir sleep(3 s) entre T0 e T3; deve confirmar que a pending de A continua instalada antes do retry e que o hub a promove depois do primeiro frame autenticado no epoch novo. O hold de 120 s tem margem ampla para a execução sem espera; se a fixture adicionar pausas ou ficar bloqueada, essa premissa precisa ser reavaliada.

## Conclusão

P399 não tem conflito com o prazo de expiração responder quando seus offsets são simulados sem espera real. A resposta guardada e a pending de A continuam disponíveis para o retry em T3; esse resultado depende de não confundir os três domínios temporais. É qualificação estática do traço, não execução. P292-FIP-02, Gate A00 e P35 permanecem pendentes; nenhuma seleção, nota, dependência ou arquitetura muda. [P399 — sequência espaçada](A00-P399-FIPS-V053-FMP-RETRY-SPACING-TRACE-2026-12-15.md) · [P396 — clock do limiter](A00-P396-FIPS-V053-TEST-CLOCK-OBSERVER-COMPATIBILITY-2026-12-15.md).
