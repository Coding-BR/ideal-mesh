# Registro A00 P416 — fronteira de D5 e socket de peer

Data: 15/12/2026.

- **Objetivo:** reconciliar a proposta D5 com a sequência normativa G1/G2 e com a conexão LAN direta de D4.
- **Escopo:** leitura de SPEC v0.9, P293, P378, P207 e P381; sem seleção de transporte ou candidato.
- **Risco tratado:** proibir por engano o socket necessário ao peer, misturar socket peer-a-peer com listener público/IPC, ou antecipar daemon/ACL para G1.
- **Interfaces/arquitetura:** documentação de aceite apenas. Nenhum código, API, dependência, SPEC, ADR, snapshot, nota ou arquitetura muda.
- **Aceite:** diferenciar processo foreground G1, socket restrito da rede interna, serviços públicos proibidos e daemon/IPC G2; manter explícitas as decisões D3/D6/D7 ainda abertas.
- **Resultado:** recomendação de clarificação registrada em P416 e no addendum de P293. Nenhum listener, candidato, teste ou build foi iniciado; Gate A00/P35 seguem pendentes.

[Análise P416](../analysis/A00-P416-G1-D5-FOREGROUND-AND-PEER-SOCKET-SCOPE-2026-12-15.md) · [P293](../analysis/A00-P293-G1-PRODUCT-ACCEPTANCE-TRACEABILITY-2026-12-14.md).
