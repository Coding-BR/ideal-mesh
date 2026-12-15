# A00 P468 — rastreamento de `snow` no handshake rust-libp2p

- **Objetivo** — qualificar a correspondência P467 para RUSTSEC-2026-0626 no pin rust-libp2p.
- **Escopo** — leitura estática do checkout v0.57.1 e do archive `snow` 0.10.0, sem executar candidatos.
- **Riscos** — o fluxo de erro observado não prova ausência de caminhos alternativos ou exploração. A revisão especializada e os ensaios P292 continuam pendentes.
- **Interfaces** — somente documentação de auditoria. Nenhuma dependência ou arquitetura alterada.
- **Aceite** — vincular arquivos ao pin e checksum, rastrear propagação de erro e identificar as condições que ainda exigem teste.
- **Reversão** — remover o relatório e suas referências.

## Verificação

O SHA do checkout e o hash do archive coincidiram com P218. Os três arquivos de `snow` foram comparados aos membros do archive. Foram lidos os dois upgrades e os helpers de codec/handshake. A revisão estática encontrou propagação de erro nos caminhos examinados. Sem execução ou conclusão de ausência de vulnerabilidade. [Análise](../analysis/A00-P468-SNOW-LIBP2P-ROLLBACK-TRACE-2026-12-15.md).
