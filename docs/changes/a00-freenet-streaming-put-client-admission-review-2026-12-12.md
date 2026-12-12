# A00 P169 — revisão da admissão de streaming PUT no Freenet

- **Data:** 12/12/2026
- **Objetivo:** revisar o PR #6802, relacionado ao incidente #6679, na release Freenet `v0.2.177`.
- **Escopo:** classificação de payload, cota/fila por `ClientId`, ordenação de GET/UPDATE/SUBSCRIBE, handoff do permit ao driver e desconexão; fonte fixada em `725d894a545d5c80abed12f53253413d800f336f`.
- **Resultado:** 4 drivers streaming ativos e até 64 em espera por conexão; a cota considera estado + código + parâmetros acima do threshold configurado. GET/UPDATE/SUBSCRIBE da mesma conexão/chave aguardam apenas enquanto há PUT na fila.
- **Limites:** sem fairness ou teto agregado por nó; uma conexão adicional ganha nova cota. O permit segue o driver, não necessariamente o stream de transporte; fila sem deadline; payload retido limitado em contagem, não em bytes globais. Recusa gera `info!` por solicitação sem rate limit observado.
- **Verificação:** leitura estática de código e testes-fonte, não executados. Revisão upstream documenta gaps de cobertura na corrida do sweep e source pins para GET/UPDATE; sem benchmark de rede, múltiplas conexões ou memória.
- **Decisão:** nenhuma nota ou dependência muda; matriz N/D e Gate A00 PENDENTE.
- **Arquitetura e snapshots:** sem mudança no Ideal Mesh; ADRs e snapshots inalterados.
- **Relatório:** `docs/analysis/A00-P169-FREENET-STREAMING-PUT-CLIENT-ADMISSION-REVIEW-2026-12-12.md`.
