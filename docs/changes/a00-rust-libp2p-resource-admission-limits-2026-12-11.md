# A00 — admission control de recursos no rust-libp2p

**Objetivo:** verificar se os limites de conexão e a feature opcional de memória do rust-libp2p são globais, fail-closed e suficientes como teto para integração.

**Resultado:** `ConnectionLimits::default()` deixa todas as cotas em `None`, e as behaviours precisam ser compostas explicitamente. O guard de memória só barra novas admissões com base em amostra do processo; ausência inicial vira zero, falha de refresh mantém o cache, sem reserva ou evicção. P25 Noise+QUIC não ativa a feature. Sem build, testes ou medição.

**Aceite desta análise:** rastrear defaults, feature gate, chamadas de amostragem e hooks de admissão. `git diff --check`; sem build/testes/runtime.