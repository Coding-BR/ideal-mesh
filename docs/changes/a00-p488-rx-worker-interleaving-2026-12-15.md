# A00 P488 — ordem entre RX e worker FMP

- **Objetivo** — tornar o cenário P487 coerente com a prioridade e a execução sequencial do RX.
- **Escopo** — revisão do pin FIPS e extensão do ensaio sintético para representar um job do worker em voo durante o tratamento de um pacote.
- **Riscos** — a troca de sessão depende das condições do handshake, da fila e da reutilização do índice. O cenário ainda exige confirmação em execução autorizada.
- **Interfaces** — novos eventos de início e término do processamento RX, despacho e conclusão do worker no adaptador de teste.
- **Aceite** — impedir entrega do fallback enquanto o RX processa um pacote e testar conclusão do worker antes e depois da promoção.
- **Reversão** — remover a extensão do driver e o adendo. Os testes anteriores e o pin permanecem disponíveis.
- **Arquitetura** — sem mudança de arquitetura. P35 e A00 continuam pendentes.
- **Verificação local** — formatação, Clippy estrito e testes Linux passaram. Os três testes do driver cobrem as duas ordens de conclusão e a recusa de consumo durante o handler.
