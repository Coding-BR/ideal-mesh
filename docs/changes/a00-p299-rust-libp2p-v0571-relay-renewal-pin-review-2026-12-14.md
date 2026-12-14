# Registro de mudança — renovação Relay no pin rust-libp2p v0.57.1 (P299)

- **Data:** 14/12/2026.
- **Objetivo:** fixar no release a semântica de renovação sob cota global cheia e rate limit, complementando P267, que avaliou `master`/PR.
- **Escopo/interfaces:** leitura estática de `behaviour.rs`, `rate_limiter.rs` e `protocols/relay/tests/lib.rs` no SHA `2fed78f074af91e0c7440eedd08b8f898ad4a3fe`; atualiza P292-LIB-02. Nenhum código candidato ou upstream foi alterado.
- **Resultado:** renovação não ignora o teto global; se a contagem ativa já alcança `max_reservations`, é recusada. Com vaga global, limitadores de peer/IP continuam no caminho e podem consumir tokens ou negar a renovação; um limiter anterior pode consumir token antes da recusa por um posterior. Testes encontrados cobrem renovação default e recusa de reserva inicial com cota zero, sem casos de renovação no teto ou bucket customizado esgotado.
- **Verificação:** leitura dos arquivos fixados e consulta à árvore GitHub do SHA. Nenhum teste, build, relay ou tráfego foi executado.
- **Limites:** comportamento observado é estático; política desejada para slots e tokens de renovação permanece aberta. Não inferir que PR #6849 esteja integrado ao release. Matriz N/D; Gate A00 PENDENTE.
